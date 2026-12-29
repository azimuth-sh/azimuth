using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

/// <summary>Where a name leads: a unit of the area, or a place in a file of the repository outside the area.</summary>
sealed record Target(Unit? Unit, string? ToFile, int ToLine, string? Member, ISymbol Symbol)
{
    public (string?, string?, int, string?) Identity => (Unit?.Name, ToFile, ToLine, Member);
}

sealed class References(Repository repository, Units units)
{
    /// <summary>Each name below a node that binds to a symbol, with the node that writes it.</summary>
    public static IEnumerable<(SyntaxNode Node, ISymbol Symbol)> Names(SemanticModel model, SyntaxNode root)
    {
        foreach (var node in root.DescendantNodesAndSelf(node => node is not UsingDirectiveSyntax))
        {
            ISymbol? symbol = node switch
            {
                IdentifierNameSyntax { IsVar: true } => null,
                IdentifierNameSyntax or GenericNameSyntax or ElementAccessExpressionSyntax => Bound(model, node),
                ImplicitObjectCreationExpressionSyntax => model.GetTypeInfo(node).Type,
                BinaryExpressionSyntax or PrefixUnaryExpressionSyntax or PostfixUnaryExpressionSyntax =>
                    Bound(model, node) is IMethodSymbol { MethodKind: MethodKind.UserDefinedOperator } used ? used : null,
                _ => null,
            };
            if (symbol is not null) yield return (node, symbol);
        }
    }

    static ISymbol? Bound(SemanticModel model, SyntaxNode node)
    {
        var info = model.GetSymbolInfo(node);
        return info.Symbol ?? info.CandidateSymbols.FirstOrDefault();
    }

    /// <summary>Null for code outside the repository and for code that no unit holds.</summary>
    public Target? Resolve(ISymbol symbol)
    {
        if (symbol is IMethodSymbol { ReducedFrom: { } reduced }) symbol = reduced;
        symbol = symbol.OriginalDefinition;
        if (symbol is IMethodSymbol { AssociatedSymbol: { } associated }) symbol = associated;
        var (type, member) = symbol switch
        {
            INamedTypeSymbol { TypeKind: TypeKind.Error } => (null, null),
            INamedTypeSymbol named => (named, null),
            IMethodSymbol { MethodKind: MethodKind.Constructor or MethodKind.StaticConstructor } => (symbol.ContainingType, null),
            IMethodSymbol { MethodKind: MethodKind.LocalFunction or MethodKind.AnonymousFunction } => (null, null),
            IMethodSymbol or IPropertySymbol or IFieldSymbol or IEventSymbol => (symbol.ContainingType, symbol.Name),
            _ => (null, (string?)null),
        };
        if (type is null || type.IsAnonymousType || type.IsTupleType) return null;
        var declared = member is null ? type : symbol;
        var place = declared.Locations.Concat(type.Locations)
            .Where(location => location.IsInSource)
            .Select(location => (File: repository.Relative(location.SourceTree!.FilePath), Line: location.GetLineSpan().StartLinePosition.Line + 1))
            .FirstOrDefault(found => found.File is not null);
        if (place.File is null) return null;
        if (!repository.InArea(place.File)) return new Target(null, place.File, place.Line, member, symbol);

        var unit = Symbols.Top(type).DeclaringSyntaxReferences.Any(reference => reference.GetSyntax() is CompilationUnitSyntax)
            ? units.OfFile(place.File)
            : units.OfType(type, place.File);
        return unit is null ? null : new Target(unit, null, 0, member, symbol);
    }
}
