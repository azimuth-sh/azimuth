using System.Text.RegularExpressions;
using Tomlyn.Model;

namespace Azimuth.Graph.DotNet;

sealed record ProfileError(string File, int Line, string Message);

sealed record ColumnSpec(string Name, string? Source, string[] FirstOf, string? CallOn, string[] Reads, string? DeclaredAt);

sealed record Selection(
    string Form, string[] Receiver, string[] ReceiverNot, string[] Method, string[] Type, bool CalleeOutsideRepository, string[] Implements,
    string? InMethod, string? InRole, string? TypeNamed, string? NestedInKind);

sealed record FactSpec(string Name, Selection[] Select, ColumnSpec[] Columns);

/// <summary>A `[[resource]]` entry with `select`, whose `Files` is null, or with `files`.</summary>
sealed record ResourceSpec(string Kind, string Edge, PathPattern? Files, string[] Separators)
{
    /// <summary>The name with its parts joined by the first separator, so that two spellings are one name.</summary>
    public string Written(string name) => Separators.Length == 0 ? name : string.Join(Separators[0], name.Split(Separators, StringSplitOptions.None));
}

sealed record NeedSpec(
    string Name, string Kind, string? Receiver, string? Function, string? Client, string? Base, string? Host, string[] Methods, string? FromSide,
    string? Component, string? Verb, string Address, int RouteArgument, int? VerbArgument, string? VerbCall);

sealed class Kind
{
    public required string Name { get; init; }
    public required string Role { get; init; }
    public required string UnitName { get; init; }
    public required Dictionary<string, object> Match { get; init; }
    public required PathPattern[] Paths { get; init; }
    public string? Follow { get; init; }
    public string? Side { get; init; }
    public bool ReachedWith { get; init; }
    public string[] DiscoveredThrough { get; init; } = [];

    /// <summary>A kind that matches by path alone can also claim a file with no type.</summary>
    public bool MatchesByPathAlone => Match.Keys.All(key => key == "path");

    public bool NamesFile => UnitName.Contains("{file}");

    public bool TryMatchPath(string file, out Match? match)
    {
        foreach (var pattern in Paths)
            if (pattern.TryMatch(file, out match))
                return true;
        match = null;
        return false;
    }
}

sealed class PathPattern
{
    readonly Regex regex;

    public PathPattern(string pattern)
    {
        var captured = new HashSet<string>();
        var text = new System.Text.StringBuilder("^");
        for (var i = 0; i < pattern.Length; i++)
        {
            if (pattern[i] == '{' && pattern.IndexOf('}', i) is var end && end > i)
            {
                var name = pattern[(i + 1)..end];
                // A part that stands twice, as in `{Domain}/{Domain}Setup.cs`, is one text in both places.
                text.Append(captured.Add(name) ? $"(?<{name}>[^/]+)" : $"\\k<{name}>");
                i = end;
            }
            else if (pattern.AsSpan(i).StartsWith("**/")) { text.Append("(?:.*/)?"); i += 2; }
            else if (pattern.AsSpan(i).StartsWith("**")) { text.Append(".*"); i += 1; }
            else if (pattern[i] == '*') text.Append("[^/]*");
            else if (pattern[i] == '?') text.Append("[^/]");
            else text.Append(Regex.Escape(pattern[i].ToString()));
        }

        regex = new Regex(text.Append('$').ToString(), RegexOptions.CultureInvariant);
    }

    public bool TryMatch(string file, out Match? match)
    {
        var found = regex.Match(file);
        match = found.Success ? found : null;
        return found.Success;
    }
}

/// <summary>The structure profile and its concern files, read as one profile.</summary>
sealed class Profile
{
    static readonly string[] BuilderKeys = ["command", "solution"];
    static readonly string[] KindKeys = ["name", "role", "match", "unit_name", "side", "measuring", "schema", "discovered_through", "follow", "reached_with"];
    static readonly string[] MatchKeys =
    [
        "path", "implements", "nested_implements", "derives_from", "method_attribute", "dbset_of", "any_type", "run_by_start_up",
        "bound_as_options", "under_suite_path",
    ];
    static readonly string[] NeedKeys =
    [
        "name", "kind", "guarded_by", "receiver", "function", "client", "base", "host", "methods", "from_side", "component", "verb", "address",
        "route_argument", "verb_argument", "verb_call",
    ];
    static readonly string[] ResourceKeys = ["kind", "edge", "select", "name", "files", "keys", "separators"];

    public List<Kind> Kinds { get; } = [];
    public List<FactSpec> Facts { get; } = [];
    public List<NeedSpec> Needs { get; } = [];
    public List<ResourceSpec> Resources { get; } = [];
    /// <summary>The `[[resource]]` entries that read code, as facts named by their position in `Resources` with the column `name`.</summary>
    public List<FactSpec> ResourceSelections { get; } = [];
    public List<ProfileError> Errors { get; } = [];
    /// <summary>The entries that decide what is read from a file, as texts.</summary>
    public List<string> Extracting { get; } = [];
    public string Solution { get; private set; } = "";

    public static Profile Read(Options options)
    {
        var profile = new Profile();
        var first = true;
        foreach (var written in options.Profiles)
        {
            var path = Path.GetFullPath(written, options.Root);
            var table = Toml.Read(path);
            var source = new SourceFile(written, File.ReadAllLines(path));
            if (first) profile.ReadBuilder(table, source);
            first = false;
            foreach (var kind in Toml.Tables(table, "kind")) profile.ReadKind(kind, source);
            foreach (var key in new[] { "fact", "need", "resource" })
                foreach (var entry in Toml.Tables(table, key))
                    profile.Extracting.Add(key + " " + System.Text.Json.JsonSerializer.Serialize(entry));
            foreach (var need in Toml.Tables(table, "need")) profile.ReadNeed(need, source);
            foreach (var fact in Toml.Tables(table, "fact")) profile.ReadFact(fact);
            foreach (var resource in Toml.Tables(table, "resource")) profile.ReadResource(resource, source);
        }

        return profile;
    }

    sealed record SourceFile(string Name, string[] Lines)
    {
        public int LineOf(string pattern)
        {
            var at = Array.FindIndex(Lines, line => Regex.IsMatch(line, pattern));
            return at < 0 ? 1 : at + 1;
        }
    }

    void Refuse(TomlTable table, string[] known, string name, SourceFile source)
    {
        foreach (var key in table.Keys.Where(key => !known.Contains(key)))
            Errors.Add(new ProfileError(source.Name, source.LineOf($@"(^|[\s{{,]){Regex.Escape(key)}\s*="),
                $"unknown key `{key}` in `{name}`. The .NET graph builder reads {string.Join(", ", known.Select(each => $"`{each}`"))}"));
    }

    void ReadBuilder(TomlTable table, SourceFile source)
    {
        var builder = table.GetValueOrDefault("builder") as TomlTable ?? new TomlTable();
        Refuse(builder, BuilderKeys, "[builder]", source);
        if (builder.Text("solution") is { } solution) Solution = solution;
        else Errors.Add(new ProfileError(source.Name, source.LineOf(@"^\s*\[builder\]"), "`[builder]` has no `solution`, which the .NET graph builder needs"));
    }

    void ReadKind(TomlTable entry, SourceFile source)
    {
        Refuse(entry, KindKeys, "[[kind]]", source);
        var match = entry.GetValueOrDefault("match") as TomlTable ?? new TomlTable();
        Refuse(match, MatchKeys, "match", source);
        Kinds.Add(new Kind
        {
            Name = entry.Text("name") ?? "",
            Role = entry.Text("role") ?? "",
            UnitName = entry.Text("unit_name") ?? "",
            Match = match.ToDictionary(pair => pair.Key, pair => pair.Value),
            Paths = Toml.Strings(match.GetValueOrDefault("path")).Select(path => new PathPattern(path)).ToArray(),
            Follow = entry.Text("follow"),
            Side = entry.Text("side"),
            ReachedWith = entry.ContainsKey("reached_with"),
            DiscoveredThrough = Toml.Strings(entry.GetValueOrDefault("discovered_through")),
        });
    }

    void ReadNeed(TomlTable entry, SourceFile source)
    {
        Refuse(entry, NeedKeys, "[[need]]", source);
        int? Position(string key) => entry.GetValueOrDefault(key) is long at ? (int)at : null;
        Needs.Add(new NeedSpec(
            entry.Text("name") ?? "", entry.Text("kind") ?? "route", entry.Text("receiver"), entry.Text("function"), entry.Text("client"),
            entry.Text("base"), entry.Text("host"), Toml.Strings(entry.GetValueOrDefault("methods")), entry.Text("from_side"),
            entry.Text("component"), entry.Text("verb"), entry.Text("address") ?? "path", Position("route_argument") ?? 0, Position("verb_argument"),
            entry.Text("verb_call")));
    }

    void ReadResource(TomlTable entry, SourceFile source)
    {
        Refuse(entry, ResourceKeys, "[[resource]]", source);
        if (entry.Text("keys") is { } keys && keys != "json")
            Errors.Add(new ProfileError(source.Name, source.LineOf($@"^\s*keys\s*=\s*[""']{Regex.Escape(keys)}[""']"),
                $"unknown value `{keys}` of `keys` in `[[resource]]`. The .NET graph builder reads `json`"));
        if (entry.Text("files") is null)
            ResourceSelections.Add(new FactSpec(Resources.Count.ToString(), Selections(entry), [new ColumnSpec("name", entry.Text("name"), [], null, [], null)]));
        Resources.Add(new ResourceSpec(
            entry.Text("kind") ?? "", entry.Text("edge") ?? "", entry.Text("files") is { } files ? new PathPattern(files) : null,
            Toml.Strings(entry.GetValueOrDefault("separators"))));
    }

    static Selection[] Selections(TomlTable entry)
    {
        var selections = new List<Selection>();
        foreach (var selection in Toml.Tables(entry, "select"))
            foreach (var (form, value) in selection)
            {
                var body = value as TomlTable ?? new TomlTable();
                string[] Texts(string key) => Toml.Strings(body.GetValueOrDefault(key));
                selections.Add(new Selection(form, Texts("receiver"), Texts("receiver_not"), Texts("method"), Texts("type"),
                    body.GetValueOrDefault("callee_outside_repository") is true, Texts("implements"), body.Text("in_method"), body.Text("in_role"),
                    body.Text("of_type_named"), body.Text("nested_in_kind")));
            }

        return selections.ToArray();
    }

    void ReadFact(TomlTable entry)
    {
        var columns = new List<ColumnSpec>();
        if (entry.GetValueOrDefault("columns") is TomlTable described)
            foreach (var (name, value) in described)
                columns.Add(value is TomlTable form
                    ? new ColumnSpec(name, null, Toml.Strings(form.GetValueOrDefault("first_of")), form.Text("call_on"),
                        Toml.Strings(form.GetValueOrDefault("reads")), form.Text("declared_at"))
                    : new ColumnSpec(name, value as string, [], null, [], null));
        Facts.Add(new FactSpec(entry.Text("name") ?? "", Selections(entry), columns.ToArray()));
    }
}
