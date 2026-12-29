using System.Text;
using System.Text.Json;

namespace Azimuth.Graph.DotNet;

/// <summary>A call whose resource name cannot be read.</summary>
sealed record UnreadName(Unit Unit, string File, int Line);

/// <summary>The edges between units and resources that the `[[resource]]` entries find, in code and in files.</summary>
sealed class Resources
{
    readonly List<Row> rows = [];
    readonly HashSet<(string File, int Line, string Kind, string Name, string Edge)> seen = [];

    public IEnumerable<Row> Rows => rows.OrderBy(row => row.File, StringComparer.Ordinal).ThenBy(row => row.Line);
    public List<UnreadName> NotRead { get; } = [];
    public List<(string Path, string Reason)> Unreadable { get; } = [];

    public Resources(Repository repository, Profile profile, Units units, List<FileRecord> area)
    {
        foreach (var file in area)
            foreach (var site in file.Resources)
            {
                var unit = units.Holding(file.Path, site.Holder);
                if (site.InRole is { } role && unit?.Kind.Role != role) continue;
                if (site.NestedInKind is { } kind && unit?.Kind.Name != kind) continue;
                var spec = profile.Resources[int.Parse(site.Fact)];
                if (site.Columns.TryGetValue("name", out var name)) Add(spec, spec.Written(name), unit, file.Path, site.Line);
                else if (unit is not null && !NotRead.Contains(new UnreadName(unit, file.Path, site.Line)))
                    NotRead.Add(new UnreadName(unit, file.Path, site.Line));
            }

        ReadFiles(repository, profile, units);
    }

    void ReadFiles(Repository repository, Profile profile, Units units)
    {
        var specs = profile.Resources.Where(spec => spec.Files is not null).ToList();
        if (specs.Count == 0) return;
        foreach (var path in Projects.ScanFolder(repository.Root, "*"))
        {
            if (repository.Relative(path) is not { } file || !repository.InArea(file)) continue;
            var matching = specs.Where(spec => spec.Files!.TryMatch(file, out _)).ToList();
            if (matching.Count == 0) continue;
            var bytes = File.ReadAllBytes(path);
            // A source file is already in the units of its types.
            if (!file.EndsWith(".cs", StringComparison.OrdinalIgnoreCase)) units.ReadFile(file, LineCount(bytes), profile.Kinds);
            var unit = units.All.FirstOrDefault(each => each.Files.ContainsKey(file));
            List<(string[] Path, int Line)> keys;
            try
            {
                keys = JsonKeys(bytes);
            }
            catch (JsonException fault)
            {
                Unreadable.Add((file, $"no JSON at line {fault.LineNumber + 1}: {fault.Message.Split(" LineNumber:")[0]}"));
                continue;
            }

            foreach (var spec in matching)
                foreach (var (names, line) in keys)
                    // `:` is how .NET configuration writes a path, for a finder that states no separator.
                    Add(spec, spec.Written(string.Join(spec.Separators.FirstOrDefault() ?? ":", names)), unit, file, line);
        }
    }

    void Add(ResourceSpec spec, string name, Unit? unit, string file, int line)
    {
        if (!seen.Add((file, line, spec.Kind, name, spec.Edge))) return;
        var columns = new SortedDictionary<string, string>(StringComparer.Ordinal) { ["kind"] = spec.Kind, ["name"] = name, ["edge"] = spec.Edge };
        rows.Add(new Row(unit, file, line, columns));
    }

    static int LineCount(byte[] bytes) => Math.Max(1, bytes.Count(each => each == '\n') + (bytes is [.., (byte)'\n'] ? 0 : 1));

    /// <summary>Each key that holds a value, not an object, with the names from the top of the file to it.</summary>
    static List<(string[] Path, int Line)> JsonKeys(byte[] bytes)
    {
        ReadOnlySpan<byte> text = bytes;
        if (text.StartsWith(Encoding.UTF8.Preamble)) text = text[Encoding.UTF8.Preamble.Length..];
        // The settings of .NET may hold comments and trailing commas.
        var reader = new Utf8JsonReader(text, new JsonReaderOptions { CommentHandling = JsonCommentHandling.Skip, AllowTrailingCommas = true });
        var keys = new List<(string[], int)>();
        var names = new List<string>();
        (string Name, int Line)? key = null;
        var line = 1;
        var counted = 0;
        while (reader.Read())
        {
            if (reader.TokenType == JsonTokenType.PropertyName)
            {
                var at = (int)reader.TokenStartIndex;
                line += text[counted..at].Count((byte)'\n');
                counted = at;
                key = (reader.GetString()!, line);
            }
            else if (reader.TokenType == JsonTokenType.StartObject)
            {
                // The object at the top has no key.
                if (key is { } holding) names.Add(holding.Name);
                key = null;
            }
            else if (reader.TokenType == JsonTokenType.EndObject)
            {
                if (names.Count > 0) names.RemoveAt(names.Count - 1);
            }
            else if (key is { } holding)
            {
                keys.Add(([.. names, holding.Name], holding.Line));
                key = null;
                reader.Skip();
            }
        }

        return keys;
    }
}
