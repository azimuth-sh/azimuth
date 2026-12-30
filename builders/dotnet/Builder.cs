using System.Text.Json;
using System.Text.Json.Nodes;

namespace Azimuth.Graph.DotNet;

/// <summary>One pass over the code of an area, printed as one `graph-1` document.</summary>
static class Builder
{
    public static async Task<int> Run(Options options, string version, string sdk)
    {
        var document = new JsonObject
        {
            ["format"] = "graph-1",
            ["builder"] = new JsonObject { ["name"] = "azimuth-graph-dotnet", ["version"] = version },
        };
        var profile = Profile.Read(options);
        if (profile.Errors.Count > 0)
        {
            document["errors"] = Array(profile.Errors.Select(error => new JsonObject { ["file"] = error.File, ["line"] = error.Line, ["message"] = error.Message }));
            Print(document);
            return 0;
        }

        var repository = new Repository(options);
        var folder = options.Cache is null ? null : Path.GetFullPath(options.Cache, repository.Root);
        var meta = new CacheMeta(Cache.Format, version, typeof(Builder).Module.ModuleVersionId.ToString(), sdk, repository.Root,
            Cache.Setup(repository.Root, profile.Solution), Cache.DigestOfProfile(repository, profile));
        var (compile, files) = await new Pass(repository, profile).Run(folder, meta);
        var all = files.ToList();
        var area = all.Where(file => repository.InArea(file.Path)).ToList();
        var members = new Members(all);
        var units = new Units(profile, area, new Matching(repository, all, new StartUp(profile, repository, all, members)));
        // Before anything lists the units, because reading the files of the finders can add units.
        var resources = new Resources(repository, profile, units, area);
        var references = new References(repository, units);
        var routes = new Routes(repository, units, area);

        document["units"] = Array(units.All.OrderBy(unit => profile.Kinds.IndexOf(unit.Kind)).ThenBy(unit => unit.Name, StringComparer.Ordinal)
            .Select(unit => UnitJson(repository, units, unit)));
        document["unclaimed"] = Array(units.Unclaimed.Select(file => JsonValue.Create(file)!));
        document["unreadable"] = Array(area.Where(file => file.Error is not null).Select(file => (file.Path, Reason: file.Error!)).Concat(resources.Unreadable)
            .Select(file => new JsonObject { ["file"] = file.Path, ["reason"] = file.Reason }));
        document["references"] = Array(ReferenceEntries(references, units, routes, area));
        document["implementations"] = Array(new Implementations(repository, profile, units, members).Read(area).Select(ImplementationJson));
        var needs = new Needs(profile, units, area, new WiredBases(repository, profile, compile));
        document["needs"] = Array(needs.All.Select(need => new JsonObject
        {
            ["unit"] = need.Unit.Name,
            ["kind"] = need.Kind,
            ["address"] = need.Address,
            ["finder"] = need.Finder,
            ["file"] = need.File,
            ["line"] = need.Line,
        }));
        document["unread"] = Array(needs.NotRead.Select(call => new JsonObject
        {
            ["unit"] = call.Unit.Name,
            ["finder"] = call.Finder,
            ["file"] = call.File,
            ["line"] = call.Line,
            ["reason"] = call.Reason,
        }).Concat(resources.NotRead.Select(call => new JsonObject
        {
            ["unit"] = call.Unit.Name,
            ["file"] = call.File,
            ["line"] = call.Line,
            ["reason"] = "the name cannot be read",
        })));
        document["offers"] = Array(routes.Offers.Distinct().OrderBy(offer => offer.File, StringComparer.Ordinal).ThenBy(offer => offer.Line).ThenBy(offer => offer.Route, StringComparer.Ordinal)
            .Select(offer => new JsonObject { ["unit"] = offer.Unit.Name, ["kind"] = "route", ["address"] = offer.Route, ["file"] = offer.File, ["line"] = offer.Line }));
        document["library_projects"] = Array(compile.Wiring.Libraries.OrderBy(library => library.File, StringComparer.Ordinal).ThenBy(library => library.Line)
            .Select(library => new JsonObject { ["project"] = library.Project, ["folder"] = library.Folder, ["file"] = library.File, ["line"] = library.Line }));
        document["tests"] = Array(new Tests(units, references, members).Read(area).Select(test => TestJson(test, needs)));

        var facts = new JsonObject();
        foreach (var (name, rows) in new DeclaredFacts(units, all).Read(profile.Facts, area))
            facts[name] = Array(rows.Select(RowJson));
        facts["package"] = Array(compile.Packages.OrderBy(use => use.Project, StringComparer.Ordinal).ThenBy(use => use.Package, StringComparer.Ordinal).Select(use => new JsonObject
        {
            ["file"] = use.File,
            ["line"] = 1,
            ["columns"] = new JsonObject { ["project"] = use.Project, ["package"] = use.Package },
        }));
        if (profile.Resources.Count > 0) facts["resource"] = Array(resources.Rows.Select(RowJson));
        document["facts"] = facts;
        if (folder is not null) Cache.Save(folder, new Cached(meta, compile, files, []));
        Print(document);
        return 0;
    }

    static void Print(JsonObject document) => Console.Out.WriteLine(document.ToJsonString(new JsonSerializerOptions { WriteIndented = true }));

    static JsonArray Array(IEnumerable<JsonNode> entries) => new(entries.ToArray<JsonNode?>());

    static JsonObject UnitJson(Repository repository, Units units, Unit unit)
    {
        var json = new JsonObject
        {
            ["name"] = unit.Name,
            ["kind"] = unit.Kind.Name,
            ["role"] = unit.Kind.Role,
            ["files"] = Array(unit.Files.Select(file => new JsonObject { ["file"] = file.Key, ["first_line"] = file.Value.First, ["last_line"] = file.Value.Last })),
        };
        if (unit.ReachedWithType is not { Place: { } place } argument) return json;
        if (!repository.InArea(place.File))
            json["reached_with"] = new JsonArray(new JsonObject { ["file"] = place.File, ["line"] = place.Line });
        else if (argument.Key is { } key && units.OfType(key, place.File) is { } reached)
            json["reached_with"] = new JsonArray(reached.Name);
        return json;
    }

    static IEnumerable<JsonObject> ReferenceEntries(References references, Units units, Routes routes, List<FileRecord> area)
    {
        var found = new Dictionary<(string From, (string?, string?, int, string?) To, bool Registers, string? Property), JsonObject>();
        foreach (var file in area)
            foreach (var reference in file.References)
            {
                if (references.Resolve(reference.To) is not { } target) continue;
                if (units.Holding(file.Path, reference.Holder) is not { } from || from == target.Unit) continue;
                var registers = routes.Registering.Contains((file.Path, new Span(reference.Start, reference.Length)));
                var property = from.Kind.Follow is null ? null : reference.Property;
                var key = (from.Name, target.Identity, registers, property);
                if (found.ContainsKey(key)) continue;
                var json = TargetJson(target);
                json.Insert(0, "from", from.Name);
                if (registers) json["registers"] = true;
                if (property is not null) json["in_property"] = property;
                json["file"] = file.Path;
                json["line"] = reference.Line;
                found[key] = json;
            }

        return found.Values;
    }

    static JsonObject TargetJson(Target target)
    {
        var json = new JsonObject();
        if (target.Unit is not null) json["to"] = target.Unit.Name;
        else
        {
            json["to_file"] = target.ToFile;
            json["to_line"] = target.ToLine;
        }

        if (target.Member is not null) json["member"] = target.Member;
        return json;
    }

    static JsonObject ImplementationJson(Implementation implementation)
    {
        var json = new JsonObject { ["unit"] = implementation.Unit.Name };
        if (implementation.Interface is not null) json["interface"] = implementation.Interface.Name;
        if (implementation.InterfaceFile is not null)
        {
            json["interface_file"] = implementation.InterfaceFile;
            json["interface_line"] = implementation.InterfaceLine;
        }

        json["interface_type"] = implementation.InterfaceType;
        json["members"] = Array(implementation.Members.Select(member => JsonValue.Create(member)!));
        json["file"] = implementation.File;
        json["line"] = implementation.Line;
        return json;
    }

    static JsonObject TestJson(Test test, Needs needs)
    {
        var (addresses, notRead) = needs.Within(test.Spans);
        return new JsonObject
        {
            ["unit"] = test.Unit.Name,
            ["file"] = test.File,
            ["first_line"] = test.FirstLine,
            ["last_line"] = test.LastLine,
            ["references"] = Array(test.References.Select(TargetJson)),
            ["needs"] = Array(addresses.Select(address => JsonValue.Create(address)!)),
            ["unread"] = Array(notRead.Select(call => new JsonObject { ["file"] = call.File, ["line"] = call.Line })),
        };
    }

    static JsonObject RowJson(Row row)
    {
        var json = new JsonObject();
        if (row.Unit is not null) json["unit"] = row.Unit.Name;
        json["file"] = row.File;
        json["line"] = row.Line;
        var columns = new JsonObject();
        foreach (var (name, value) in row.Columns) columns[name] = value;
        json["columns"] = columns;
        return json;
    }
}
