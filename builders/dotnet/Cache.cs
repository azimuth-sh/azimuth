using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

namespace Azimuth.Graph.DotNet;

/// <summary>What a cache was written from. A pass with another one of these values takes nothing from the cache.</summary>
sealed record CacheMeta(int Format, string Builder, string Build, string Sdk, string Root, SortedDictionary<string, string> Setup, string Profile);

sealed record Cached(CacheMeta Meta, CompileInputs Compile, FileRecord[] Files, Dictionary<string, string[]> Names);

sealed record Stored(CacheMeta Meta, Dictionary<string, string> Data);

static class Cache
{
    // Another number makes every cache written before it a full pass.
    public const int Format = 3;

    public static string Digest(byte[] bytes) => Convert.ToHexString(SHA256.HashData(bytes)).ToLowerInvariant();

    public static string DigestOfFile(string path) => Digest(File.ReadAllBytes(path));

    /// <summary>The digests of the files that MSBuild reads to evaluate the projects.</summary>
    public static SortedDictionary<string, string> Setup(string root, string solution)
    {
        var digests = new SortedDictionary<string, string>(StringComparer.Ordinal);
        void Add(string path)
        {
            if (File.Exists(path)) digests[Path.GetRelativePath(root, path)] = DigestOfFile(path);
        }

        void Walk(string folder)
        {
            foreach (var file in Directory.EnumerateFiles(folder))
            {
                var name = Path.GetFileName(file);
                var project = name.EndsWith(".csproj", StringComparison.OrdinalIgnoreCase);
                if (!project && name is not ("Directory.Build.props" or "Directory.Build.targets" or "Directory.Packages.props" or "global.json")
                    && !name.Equals("nuget.config", StringComparison.OrdinalIgnoreCase)) continue;
                Add(file);
                if (project) Add(Path.Combine(folder, "obj", "project.assets.json"));
            }

            foreach (var child in Directory.EnumerateDirectories(folder))
                if (Path.GetFileName(child) is not ("bin" or "obj" or "node_modules" or ".git" or ".azimuth")) Walk(child);
        }

        Add(Path.GetFullPath(solution, root));
        Walk(root);
        return digests;
    }

    /// <summary>The parts of the profile that decide what is read from a file. Kinds are matched again on every pass.</summary>
    public static string DigestOfProfile(Repository repository, Profile profile) =>
        Digest(Encoding.UTF8.GetBytes(string.Join('\n', profile.Extracting.Concat(repository.Mounts).Concat(repository.Components).Concat(repository.LibraryAreas).Append(profile.Solution))));

    /// <summary>Null with the reason when the folder holds no cache that this pass can start from.</summary>
    public static Cached? Load(string folder, CacheMeta current, out string reason)
    {
        try
        {
            var path = Path.Combine(folder, "meta.json");
            if (!File.Exists(path))
            {
                reason = "there is no cache";
                return null;
            }

            var stored = Read<Stored>(File.ReadAllBytes(path));
            var meta = stored.Meta?.Setup is null || stored.Data is null ? throw new JsonException("meta.json holds no description of the cache") : stored.Meta;
            var changed = current.Setup.Keys.Union(meta.Setup.Keys).Order(StringComparer.Ordinal)
                .FirstOrDefault(file => current.Setup.GetValueOrDefault(file) != meta.Setup.GetValueOrDefault(file));
            reason = meta.Format != current.Format ? "the format of the cache changed"
                : meta.Builder != current.Builder || meta.Build != current.Build ? "the builder changed"
                : meta.Sdk != current.Sdk ? $"the .NET SDK changed from {meta.Sdk} to {current.Sdk}"
                : meta.Root != current.Root ? $"the cache was written for {meta.Root}"
                : changed is not null ? $"the project setup changed: {changed}"
                : meta.Profile != current.Profile ? "a [[fact]], [[need]] or [[resource]] entry, the solution, the mounts or the components changed"
                : "";
            if (reason != "") return null;

            byte[] Data(string name)
            {
                var bytes = File.ReadAllBytes(Path.Combine(folder, name));
                return Digest(bytes) == stored.Data[name] ? bytes : throw new JsonException($"{name} is not the file that meta.json describes");
            }

            return new Cached(meta, Read<CompileInputs>(Data("compile.json")), Read<FileRecord[]>(Data("files.json")),
                Read<Dictionary<string, string[]>>(Data("names.json")));
        }
        catch (Exception fault) when (fault is IOException or UnauthorizedAccessException or JsonException or KeyNotFoundException or NotSupportedException)
        {
            reason = $"the cache cannot be read: {fault.Message}";
            return null;
        }
    }

    static T Read<T>(byte[] bytes) => JsonSerializer.Deserialize<T>(bytes) ?? throw new JsonException("the file holds no value");

    public static void Save(string folder, Cached cache)
    {
        Directory.CreateDirectory(folder);
        var names = cache.Files.SelectMany(file => file.Mentions.Select(name => (Name: name, file.Path)))
            .GroupBy(each => each.Name, each => each.Path).OrderBy(group => group.Key, StringComparer.Ordinal)
            .ToDictionary(group => group.Key, group => group.ToArray());
        var data = new Dictionary<string, string>();
        void Write<T>(string name, T value)
        {
            var bytes = JsonSerializer.SerializeToUtf8Bytes(value);
            data[name] = Digest(bytes);
            Replace(Path.Combine(folder, name), bytes);
        }

        Write("compile.json", cache.Compile);
        Write("files.json", cache.Files);
        Write("names.json", names);
        // Last, so that a pass that was cut leaves no cache that reads as whole.
        Replace(Path.Combine(folder, "meta.json"), JsonSerializer.SerializeToUtf8Bytes(new Stored(cache.Meta, data)));
    }

    static void Replace(string path, byte[] bytes)
    {
        var temporary = $"{path}.{Environment.ProcessId}.tmp";
        File.WriteAllBytes(temporary, bytes);
        File.Move(temporary, path, true);
    }
}
