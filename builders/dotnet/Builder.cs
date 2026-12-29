using System.Text.Json;
using System.Text.Json.Nodes;
using Microsoft.CodeAnalysis;

namespace Azimuth.Graph.DotNet;

/// <summary>One pass over the code of an area, printed as one `graph-1` document.</summary>
static class Builder
{
    public static async Task<int> Run(Options options, string version)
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
        var (files, packages) = await Projects.Load(repository, profile.Solution);
        var units = new Units(repository, profile, files, new StartUp(profile, files));
        var references = new References(repository, units);
        var routes = new Routes(repository, units, files);

        document["units"] = Array(units.All.OrderBy(unit => profile.Kinds.IndexOf(unit.Kind)).ThenBy(unit => unit.Name, StringComparer.Ordinal)
            .Select(unit => UnitJson(repository, units, unit)));
        document["unclaimed"] = Array(units.Unclaimed.Select(file => JsonValue.Create(file)!));
        document["unreadable"] = Array(Unreadable(files));
        document["references"] = Array(ReferenceEntries(references, units, routes, files));
        document["implementations"] = Array(new Implementations(repository, profile, units, files).Read().Select(ImplementationJson));
        document["needs"] = new JsonArray();
        document["offers"] = Array(routes.Offers.Distinct().OrderBy(offer => offer.File, StringComparer.Ordinal).ThenBy(offer => offer.Line).ThenBy(offer => offer.Route, StringComparer.Ordinal)
            .Select(offer => new JsonObject { ["unit"] = offer.Unit.Name, ["kind"] = "route", ["address"] = offer.Route, ["file"] = offer.File, ["line"] = offer.Line }));
        document["tests"] = Array(new Tests(units, references, files).Read().Select(TestJson));

        var facts = new JsonObject();
        foreach (var (name, rows) in new DeclaredFacts(repository, units).Read(profile.Facts, files))
            facts[name] = Array(rows.Select(RowJson));
        facts["package"] = Array(packages.OrderBy(use => use.Project, StringComparer.Ordinal).ThenBy(use => use.Package, StringComparer.Ordinal).Select(use => new JsonObject
        {
            ["file"] = use.File,
            ["line"] = 1,
            ["columns"] = new JsonObject { ["project"] = use.Project, ["package"] = use.Package },
        }));
        document["facts"] = facts;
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
        if (unit.ReachedWithType is not { } argument) return json;
        var place = argument.OriginalDefinition.Locations.Where(location => location.IsInSource)
            .Select(location => (File: repository.Relative(location.SourceTree!.FilePath), Line: location.GetLineSpan().StartLinePosition.Line + 1))
            .FirstOrDefault(found => found.File is not null);
        if (place.File is null) return json;
        if (!repository.InArea(place.File))
            json["reached_with"] = new JsonArray(new JsonObject { ["file"] = place.File, ["line"] = place.Line });
        else if (argument is INamedTypeSymbol type && units.OfType(type, place.File) is { } reached)
            json["reached_with"] = new JsonArray(reached.Name);
        return json;
    }

    static IEnumerable<JsonObject> Unreadable(List<CodeFile> files)
    {
        foreach (var file in files.Where(file => file.InArea))
        {
            var error = file.Model.GetDiagnostics().Where(diagnostic => diagnostic.Severity == DiagnosticSeverity.Error)
                .OrderBy(diagnostic => diagnostic.Location.SourceSpan.Start).FirstOrDefault();
            if (error is null) continue;
            var line = error.Location.GetLineSpan().StartLinePosition.Line + 1;
            yield return new JsonObject
            {
                ["file"] = file.Path,
                ["reason"] = $"error {error.Id} at line {line}: {error.GetMessage(System.Globalization.CultureInfo.InvariantCulture)}",
            };
        }
    }

    static IEnumerable<JsonObject> ReferenceEntries(References references, Units units, Routes routes, List<CodeFile> files)
    {
        var found = new Dictionary<(string From, (string?, string?, int, string?) To, bool Registers, string? Property), JsonObject>();
        foreach (var file in files.Where(file => file.InArea))
            foreach (var (node, symbol) in References.Names(file.Model, file.Tree.GetRoot()))
            {
                if (references.Resolve(symbol) is not { } target) continue;
                if (units.Holding(file, node) is not { } from || from == target.Unit) continue;
                var registers = routes.Registering.Contains(node);
                var property = from.Kind.Follow is null ? null : PropertyHolding(node);
                var key = (from.Name, target.Identity, registers, property);
                if (found.ContainsKey(key)) continue;
                var json = TargetJson(target);
                json.Insert(0, "from", from.Name);
                if (registers) json["registers"] = true;
                if (property is not null) json["in_property"] = property;
                json["file"] = file.Path;
                json["line"] = Symbols.LineOf(node);
                found[key] = json;
            }

        return found.Values;
    }

    static string? PropertyHolding(SyntaxNode node) =>
        node.Ancestors().OfType<Microsoft.CodeAnalysis.CSharp.Syntax.MemberDeclarationSyntax>().FirstOrDefault()
            is Microsoft.CodeAnalysis.CSharp.Syntax.PropertyDeclarationSyntax property ? property.Identifier.Text : null;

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

    static JsonObject TestJson(Test test) => new()
    {
        ["unit"] = test.Unit.Name,
        ["file"] = test.File,
        ["first_line"] = test.FirstLine,
        ["last_line"] = test.LastLine,
        ["references"] = Array(test.References.Select(TargetJson)),
        ["needs"] = new JsonArray(),
        ["unread"] = new JsonArray(),
    };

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
