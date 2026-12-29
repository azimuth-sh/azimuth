using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

sealed record Implementation(Unit Unit, Unit? Interface, string? InterfaceFile, int InterfaceLine, string InterfaceType, SortedSet<string> Members, string File, int Line);

/// <summary>The interfaces and base classes that the code declares, with the members that each implementation gives.</summary>
sealed class Implementations(Repository repository, Profile profile, Units units, List<CodeFile> files)
{
    readonly Dictionary<SyntaxTree, SemanticModel> models = files.ToDictionary(file => file.Tree, file => file.Model);

    public IEnumerable<Implementation> Read()
    {
        var discovered = profile.Kinds.SelectMany(kind => kind.DiscoveredThrough).ToHashSet();
        var found = new SortedDictionary<(string Unit, string Type), Implementation>();
        foreach (var declared in units.Types)
            foreach (var type in Symbols.AllNested(declared.Symbol).Prepend(declared.Symbol).Where(type => type.TypeKind is TypeKind.Class or TypeKind.Struct))
            {
                var syntax = type.DeclaringSyntaxReferences.Select(reference => (Node: reference.GetSyntax(), File: repository.Relative(reference.SyntaxTree.FilePath)))
                    .Where(part => part.File is not null && repository.InArea(part.File)).OrderBy(part => part.File, StringComparer.Ordinal).ToList();
                if (syntax.Count == 0) continue;
                var unit = units.OfType(declared.Symbol, syntax[0].File);
                if (unit is null) continue;
                foreach (var face in type.AllInterfaces.Concat(Symbols.Bases(type).Where(each => each.SpecialType == SpecialType.None)))
                {
                    var name = Symbols.FullName(face);
                    var place = face.OriginalDefinition.Locations.Where(location => location.IsInSource)
                        .Select(location => (File: repository.Relative(location.SourceTree!.FilePath), Line: location.GetLineSpan().StartLinePosition.Line + 1))
                        .FirstOrDefault(each => each.File is not null);
                    Unit? faceUnit = null;
                    if (place.File is null)
                    {
                        if (!discovered.Contains(name)) continue;
                    }
                    else if (repository.InArea(place.File))
                    {
                        faceUnit = units.OfType(face.OriginalDefinition, place.File);
                        if (faceUnit is null || faceUnit == unit) continue;
                    }

                    var members = Members(type, face);
                    if (members.Count == 0) continue;
                    var key = (unit.Name, name);
                    if (found.TryGetValue(key, out var known))
                    {
                        known.Members.UnionWith(members);
                        continue;
                    }

                    var (file, line) = NamedAt(syntax.Select(part => (part.Node, part.File!)).ToList(), face);
                    var outside = place.File is not null && faceUnit is null;
                    found[key] = new Implementation(unit, faceUnit, outside ? place.File : null, outside ? place.Line : 0, name, members, file, line);
                }
            }

        return found.Values;
    }

    /// <summary>The entry of a base list that names the interface, or else the type's own declaration.</summary>
    (string File, int Line) NamedAt(List<(SyntaxNode Node, string File)> parts, INamedTypeSymbol face)
    {
        foreach (var (node, file) in parts)
            if (node is TypeDeclarationSyntax { BaseList: { } list })
                foreach (var entry in list.Types)
                    if (SymbolEqualityComparer.Default.Equals(models[node.SyntaxTree].GetTypeInfo(entry.Type).Type, face))
                        return (file, Symbols.LineOf(entry));
        return (parts[0].File, Symbols.LineOf(parts[0].Node));
    }

    SortedSet<string> Members(INamedTypeSymbol type, INamedTypeSymbol face)
    {
        var members = face.GetMembers().Where(member => member is IMethodSymbol { MethodKind: MethodKind.Ordinary } or IPropertySymbol or IEventSymbol).ToList();
        var given = new HashSet<ISymbol>(SymbolEqualityComparer.Default);
        foreach (var member in members)
        {
            if (face.TypeKind == TypeKind.Interface)
            {
                if (type.FindImplementationForInterfaceMember(member) is { } implementation && SymbolEqualityComparer.Default.Equals(implementation.ContainingType, type))
                    given.Add(member.OriginalDefinition);
            }
            else if (type.GetMembers(member.Name).Any(own => Overridden(own).Any(each => SymbolEqualityComparer.Default.Equals(each, member))))
                given.Add(member.OriginalDefinition);
        }

        // A member of the interface that calls a given one leads to the implementation too.
        for (var grown = true; grown;)
        {
            grown = false;
            foreach (var member in members)
                if (!given.Contains(member.OriginalDefinition) && Calls(member, given))
                    grown = given.Add(member.OriginalDefinition);
        }

        return new SortedSet<string>(given.Select(member => member.Name), StringComparer.Ordinal);
    }

    static IEnumerable<ISymbol> Overridden(ISymbol member)
    {
        static ISymbol? Above(ISymbol each) => each switch
        {
            IMethodSymbol method => method.OverriddenMethod,
            IPropertySymbol property => property.OverriddenProperty,
            IEventSymbol happened => happened.OverriddenEvent,
            _ => null,
        };
        for (var above = Above(member); above is not null; above = Above(above))
            yield return above;
    }

    bool Calls(ISymbol member, HashSet<ISymbol> given) =>
        member.OriginalDefinition.DeclaringSyntaxReferences.Select(reference => reference.GetSyntax()).Any(node =>
            models.TryGetValue(node.SyntaxTree, out var model)
            && References.Names(model, node).Any(name => given.Contains((name.Symbol is IMethodSymbol { ReducedFrom: { } reduced } ? reduced : name.Symbol).OriginalDefinition)));
}
