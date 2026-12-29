using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

static class BaseReading
{
    /// <summary>Each interface and base class of each class, with the members that the class itself gives.</summary>
    public static Base[] Read(Repository repository, SemanticModel model, SyntaxNode root)
    {
        var found = new List<Base>();
        foreach (var node in root.DescendantNodes().OfType<TypeDeclarationSyntax>())
        {
            if (model.GetDeclaredSymbol(node) is not INamedTypeSymbol { TypeKind: TypeKind.Class or TypeKind.Struct } type) continue;
            foreach (var face in type.AllInterfaces.Concat(Symbols.Bases(type).Where(each => each.SpecialType == SpecialType.None)))
            {
                var members = face.GetMembers().Where(member => member is IMethodSymbol { MethodKind: MethodKind.Ordinary } or IPropertySymbol or IEventSymbol).ToList();
                var entry = node.BaseList?.Types.FirstOrDefault(entry => SymbolEqualityComparer.Default.Equals(model.GetTypeInfo(entry.Type).Type, face));
                found.Add(new Base(
                    Symbols.Key(Symbols.Top(type)), Symbols.Key(type), Symbols.FullName(face), Symbols.Key(Symbols.Top(face.OriginalDefinition)),
                    repository.PlaceOf(face.OriginalDefinition.Locations),
                    members.Where(member => Gives(type, face, member)).Select(member => Symbols.Id(member.OriginalDefinition)).OfType<string>().ToArray(),
                    members.Select(member => Symbols.Id(member.OriginalDefinition) is { } id ? new MemberName(id, member.Name) : null).OfType<MemberName>().ToArray(),
                    entry is null ? null : Symbols.LineOf(entry), Symbols.LineOf(node), node.SpanStart));
            }
        }

        return found.ToArray();
    }

    static bool Gives(INamedTypeSymbol type, INamedTypeSymbol face, ISymbol member) =>
        face.TypeKind == TypeKind.Interface
            ? type.FindImplementationForInterfaceMember(member) is { } implementation && SymbolEqualityComparer.Default.Equals(implementation.ContainingType, type)
            : type.GetMembers(member.Name).Any(own => Overridden(own).Any(each => SymbolEqualityComparer.Default.Equals(each, member)));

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
}

sealed record Implementation(Unit Unit, Unit? Interface, string? InterfaceFile, int InterfaceLine, string InterfaceType, SortedSet<string> Members, string File, int Line);

/// <summary>The interfaces and base classes that the code declares, with the members that each implementation gives.</summary>
sealed class Implementations(Repository repository, Profile profile, Units units, Members declared)
{
    public IEnumerable<Implementation> Read(List<FileRecord> area)
    {
        var discovered = profile.Kinds.SelectMany(kind => kind.DiscoveredThrough).ToHashSet();
        var found = new SortedDictionary<(string Unit, string Type), Implementation>();
        var declarations = area.SelectMany(file => file.Bases.Select(face => (File: file.Path, Face: face))).GroupBy(each => (each.Face.TypeKey, each.Face.Face));
        foreach (var parts in declarations.Select(group => group.ToList()))
        {
            var (first, face) = parts[0];
            if (units.OfType(face.TopKey, first) is not { } unit) continue;
            Unit? faceUnit = null;
            if (face.Place is null)
            {
                if (!discovered.Contains(face.Face)) continue;
            }
            else if (repository.InArea(face.Place.File))
            {
                faceUnit = units.OfType(face.FaceKey!, face.Place.File);
                if (faceUnit is null || faceUnit == unit) continue;
            }

            var members = Given(parts.SelectMany(part => part.Face.Given).ToHashSet(), face.Members);
            if (members.Count == 0) continue;
            var key = (unit.Name, face.Face);
            if (found.TryGetValue(key, out var known))
            {
                known.Members.UnionWith(members);
                continue;
            }

            var named = parts.Where(part => part.Face.NamedLine is not null).Select(part => (part.File, Line: part.Face.NamedLine!.Value)).FirstOrDefault();
            var (file, line) = named.File is null ? (first, face.Line) : named;
            var outside = face.Place is not null && faceUnit is null;
            found[key] = new Implementation(unit, faceUnit, outside ? face.Place!.File : null, outside ? face.Place!.Line : 0, face.Face, members, file, line);
        }

        return found.Values;
    }

    /// <summary>A member of the interface that calls a given one leads to the implementation too.</summary>
    SortedSet<string> Given(HashSet<string> given, MemberName[] members)
    {
        for (var grown = true; grown;)
        {
            grown = false;
            foreach (var member in members)
                if (!given.Contains(member.Symbol) && declared.Declarations(member.Symbol).Any(part =>
                    Members.References(part.File, part.Declaration.Start, part.Declaration.Length).Any(name => name.Definition is { } used && given.Contains(used))))
                    grown = given.Add(member.Symbol);
        }

        return new SortedSet<string>(members.Where(member => given.Contains(member.Symbol)).Select(member => member.Name), StringComparer.Ordinal);
    }
}
