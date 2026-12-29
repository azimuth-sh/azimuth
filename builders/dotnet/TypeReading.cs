using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

/// <summary>What the units, the matching of kinds and the warm pass read of the types of a file.</summary>
static class TypeReading
{
    public static TopType[] Top(Repository repository, SemanticModel model, SyntaxNode root)
    {
        var found = new List<TopType>();
        foreach (var node in Symbols.TopLevelTypes(root))
        {
            if (model.GetDeclaredSymbol(node) is not INamedTypeSymbol type) continue;
            found.Add(new TopType(
                Symbols.Key(type), type.Name, Symbols.FirstLineOf(node), Symbols.LastLineOf(node),
                type.AllInterfaces.Select(face => new InterfaceUse(Symbols.FullName(face), Argument(repository, face.TypeArguments.FirstOrDefault()))).ToArray(),
                Symbols.Bases(type).Select(Symbols.FullName).ToArray(),
                Symbols.AllNested(type).SelectMany(nested => nested.AllInterfaces).Select(Symbols.FullName).Distinct().ToArray(),
                Symbols.AllNested(type).Prepend(type).SelectMany(each => each.GetMembers().OfType<IMethodSymbol>())
                    .SelectMany(method => method.GetAttributes()).Select(attribute => attribute.AttributeClass).OfType<INamedTypeSymbol>()
                    .SelectMany(used => Symbols.Bases(used).Prepend(used).Concat(used.AllInterfaces)).Select(Symbols.FullName).Distinct().ToArray()));
        }

        return found.ToArray();
    }

    static TypeArgument? Argument(Repository repository, ITypeSymbol? argument) =>
        argument is null ? null : new TypeArgument(
            argument.Name,
            argument is INamedTypeSymbol named ? Symbols.Key(Symbols.Top(named)) : null,
            repository.PlaceOf(argument.OriginalDefinition.Locations));

    public static TypeShape[] Shapes(SemanticModel model, SyntaxNode root)
    {
        var found = new List<TypeShape>();
        foreach (var node in root.DescendantNodes().Where(node => node is BaseTypeDeclarationSyntax or DelegateDeclarationSyntax))
        {
            if (model.GetDeclaredSymbol(node) is not INamedTypeSymbol type) continue;
            var bases = Symbols.Bases(type).Concat(type.Interfaces).ToList();
            // A base of a package has no record of its own, so what it gives is kept with the type that derives from it.
            var outside = bases.Where(each => each.DeclaringSyntaxReferences.Length == 0 && each.SpecialType == SpecialType.None).ToList();
            var giving = outside.Prepend(type).ToList();
            found.Add(new TypeShape(
                Symbols.Key(type), Symbols.FullName(type), node is BaseTypeDeclarationSyntax,
                bases.Select(Symbols.FullName).ToArray(),
                giving.SelectMany(each => each.GetMembers()).Where(member => member.CanBeReferencedByName).Select(member => member.Name).Distinct().ToArray(),
                giving.SelectMany(each => each.GetMembers().OfType<IPropertySymbol>())
                    .Select(property => property.Type)
                    .Select(set => set is INamedTypeSymbol { TypeArguments: [INamedTypeSymbol entity] } generic
                        && Symbols.FullName(generic) == "Microsoft.EntityFrameworkCore.DbSet<>" ? Symbols.Key(entity) : null)
                    .OfType<string>().Distinct().ToArray()));
        }

        return found.ToArray();
    }
}
