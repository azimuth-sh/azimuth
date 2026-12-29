using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

/// <summary>Where a name leads: a unit of the area, or a place in a file of the repository outside the area.</summary>
sealed record Target(Unit? Unit, string? ToFile, int ToLine, string? Member, string Symbol, bool IsMethod)
{
    public (string?, string?, int, string?) Identity => (Unit?.Name, ToFile, ToLine, Member);
}

sealed class References(Repository repository, Units units)
{
    /// <summary>Each name of a file that binds to a symbol.</summary>
    public static Reference[] Read(Repository repository, SemanticModel model, SyntaxNode root)
    {
        var found = new List<Reference>();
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
            if (symbol is null) continue;
            var definition = Symbols.Id((symbol is IMethodSymbol { ReducedFrom: { } reduced } ? reduced : symbol).OriginalDefinition);
            var property = node.Ancestors().OfType<MemberDeclarationSyntax>().FirstOrDefault() is PropertyDeclarationSyntax holding ? holding.Identifier.Text : null;
            found.Add(new Reference(node.SpanStart, node.Span.Length, Symbols.LineOf(node), Symbols.HolderOf(model, node), property, definition, Resolve(repository, symbol)));
        }

        return found.ToArray();
    }

    static ISymbol? Bound(SemanticModel model, SyntaxNode node)
    {
        var info = model.GetSymbolInfo(node);
        return info.Symbol ?? info.CandidateSymbols.FirstOrDefault();
    }

    /// <summary>Null for code outside the repository.</summary>
    static Destination? Resolve(Repository repository, ISymbol symbol)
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
        if (repository.PlaceOf(declared.Locations.Concat(type.Locations)) is not { } place) return null;
        var top = Symbols.Top(type);
        var topLevelStatements = top.DeclaringSyntaxReferences.Any(reference => reference.GetSyntax() is CompilationUnitSyntax);
        return new Destination(Symbols.Id(symbol) ?? "", Symbols.Key(top), topLevelStatements, member, symbol is IMethodSymbol, place.File, place.Line);
    }

    /// <summary>Null for code that no unit holds.</summary>
    public Target? Resolve(Destination? to)
    {
        if (to is null) return null;
        if (!repository.InArea(to.File)) return new Target(null, to.File, to.Line, to.Member, to.Symbol, to.IsMethod);
        var unit = to.TopLevelStatements ? units.OfFile(to.File) : units.OfType(to.TypeKey, to.File);
        return unit is null ? null : new Target(unit, null, 0, to.Member, to.Symbol, to.IsMethod);
    }
}
