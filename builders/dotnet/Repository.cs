using Microsoft.CodeAnalysis;
using Tomlyn;
using Tomlyn.Model;

namespace Azimuth.Graph.DotNet;

/// <summary>Paths of the repository, the mounts of the areas and the paths of the suites.</summary>
sealed class Repository
{
    readonly List<(string Area, string Mount)> mounts = [];
    readonly List<(string Name, string[] Areas)> components = [];
    readonly HashSet<string> profiled = new(StringComparer.Ordinal);

    public string Root { get; }
    public string Area { get; }
    public List<string> SuitePaths { get; } = [];

    public Repository(Options options)
    {
        Root = options.Root;
        Area = options.Area;
        var repository = Toml.Read(Path.Combine(Root, "azimuth", "repository.toml"));
        foreach (var area in Toml.Tables(repository, "area"))
        {
            if (area.ContainsKey("profile")) profiled.Add((string)area["name"]);
            foreach (var mount in Toml.Strings(area.GetValueOrDefault("mounts")))
                mounts.Add(((string)area["name"], mount.Trim('/')));
        }

        var project = Toml.Read(options.ProjectFile);
        foreach (var component in Toml.Tables(project, "component"))
            components.Add(((string)component["name"], Toml.Strings(component.GetValueOrDefault("areas"))));
        foreach (var suite in Toml.Tables(project, "suite"))
            if (suite.GetValueOrDefault("path") is string path)
                SuitePaths.Add(path.Trim('/'));
    }

    /// <summary>The path from the root, or null for a file outside the repository or among build output.</summary>
    public string? Relative(string? path)
    {
        if (string.IsNullOrEmpty(path)) return null;
        var full = Path.GetFullPath(path);
        if (!full.StartsWith(Root + Path.DirectorySeparatorChar, StringComparison.Ordinal)) return null;
        var relative = full[(Root.Length + 1)..].Replace('\\', '/');
        var folders = relative.Split('/');
        return folders.SkipLast(1).Any(folder => folder is "bin" or "obj") ? null : relative;
    }

    public IEnumerable<string> Mounts => mounts.Select(mount => mount.Area + " " + mount.Mount);

    public IEnumerable<string> Components => components.Select(component => component.Name + " " + string.Join(' ', component.Areas));

    /// <summary>A library area has a profile and no component.</summary>
    bool IsLibrary(string? area) => area is not null && profiled.Contains(area) && !components.Any(component => component.Areas.Contains(area));

    public bool AreaIsLibrary => IsLibrary(Area);

    public bool LiesInLibrary(string file) => IsLibrary(AreaOf(file));

    public IEnumerable<string> LibraryAreas => profiled.Where(IsLibrary).Order(StringComparer.Ordinal);

    /// <summary>The one component whose area holds the file, or null.</summary>
    public string? ComponentAt(string file)
    {
        var holding = components.Where(component => component.Areas.Contains(AreaOf(file))).Select(component => component.Name).ToList();
        return holding.Count == 1 ? holding[0] : null;
    }

    /// <summary>The first of the locations that is in a file of the repository.</summary>
    public Place? PlaceOf(IEnumerable<Location> locations) => locations.Where(location => location.IsInSource)
        .Select(location => Relative(location.SourceTree!.FilePath) is { } file ? new Place(file, location.GetLineSpan().StartLinePosition.Line + 1) : null)
        .FirstOrDefault(place => place is not null);

    public static bool IsUnder(string file, string folder) =>
        folder is "." or "" || file == folder || file.StartsWith(folder + "/", StringComparison.Ordinal);

    public bool InArea(string file) => AreaOf(file) == Area;

    string? AreaOf(string file) =>
        mounts.Where(mount => IsUnder(file, mount.Mount)).OrderByDescending(mount => mount.Mount == "." ? 0 : mount.Mount.Length).FirstOrDefault().Area;
}

static class Toml
{
    public static TomlTable Read(string path)
    {
        if (!File.Exists(path)) throw new BuilderFailure($"the file `{path}` does not exist");
        try
        {
            return TomlSerializer.Deserialize<TomlTable>(File.ReadAllText(path))!;
        }
        catch (TomlException fault)
        {
            throw new BuilderFailure($"the file `{path}` is no TOML: {fault.Message}");
        }
    }

    public static IEnumerable<TomlTable> Tables(TomlTable table, string key) =>
        table.GetValueOrDefault(key) is System.Collections.IEnumerable items and not string ? items.Cast<object?>().OfType<TomlTable>() : [];

    public static string[] Strings(object? value) => value switch
    {
        string one => [one],
        System.Collections.IEnumerable many => many.Cast<object>().Select(item => item.ToString()!).ToArray(),
        _ => [],
    };

    public static object? GetValueOrDefault(this TomlTable table, string key) => table.TryGetValue(key, out var value) ? value : null;

    public static string? Text(this TomlTable table, string key) => table.GetValueOrDefault(key) as string;
}
