using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

static class Symbols
{
    /// <summary>The name of a type as a profile writes it: `Namespace.Outer.Name`, with `&lt;,&gt;` for the arity of a generic type.</summary>
    public static string FullName(ITypeSymbol type)
    {
        var parts = new List<string>();
        for (ISymbol? current = type.OriginalDefinition; current is not null && current is not INamespaceSymbol { IsGlobalNamespace: true }; current = current.ContainingSymbol)
            parts.Add(current is INamedTypeSymbol { Arity: > 0 } generic ? generic.Name + "<" + new string(',', generic.Arity - 1) + ">" : current.Name);
        parts.Reverse();
        return string.Join(".", parts);
    }

    public static string? FullNameOrNull(ITypeSymbol? type) => type is null or ITypeParameterSymbol ? null : type is INamedTypeSymbol ? FullName(type) : type.ToDisplayString();

    /// <summary>One type is one key in every compilation that sees it.</summary>
    public static string Key(INamedTypeSymbol type) => type.ContainingAssembly?.Name + "|" + FullName(type);

    /// <summary>One symbol is one text in every compilation that sees it. Null for a symbol that no other file can name.</summary>
    public static string? Id(ISymbol symbol) => symbol.GetDocumentationCommentId() is { } id ? symbol.ContainingAssembly?.Name + "|" + id : null;

    /// <summary>The key of the top-level type whose declaration holds a node, or null for a node outside every type.</summary>
    public static string? HolderOf(SemanticModel model, SyntaxNode node) =>
        node.AncestorsAndSelf().FirstOrDefault(IsTopLevelType) is { } top && model.GetDeclaredSymbol(top) is INamedTypeSymbol type ? Key(type) : null;

    public static INamedTypeSymbol Top(INamedTypeSymbol type)
    {
        while (type.ContainingType is not null) type = type.ContainingType;
        return type;
    }

    public static IEnumerable<INamedTypeSymbol> Bases(INamedTypeSymbol type)
    {
        for (var current = type.BaseType; current is not null; current = current.BaseType)
            yield return current;
    }

    public static bool IsOrDerivesFrom(ITypeSymbol? type, string[] names)
    {
        if (type is not INamedTypeSymbol named || names.Length == 0) return false;
        return Bases(named).Prepend(named).Concat(named.AllInterfaces).Any(each => names.Contains(FullName(each)));
    }

    public static IMethodSymbol? Called(SemanticModel model, SyntaxNode node)
    {
        var info = model.GetSymbolInfo(node);
        return (info.Symbol ?? info.CandidateSymbols.FirstOrDefault()) as IMethodSymbol;
    }

    public static bool IsDeclaredInSource(ISymbol symbol) =>
        (symbol is IMethodSymbol { ReducedFrom: { } reduced } ? reduced : symbol).OriginalDefinition.DeclaringSyntaxReferences.Length > 0;

    public static IEnumerable<SyntaxNode> TopLevelTypes(SyntaxNode root)
    {
        foreach (var child in root.ChildNodes())
            switch (child)
            {
                case BaseNamespaceDeclarationSyntax space:
                    foreach (var inner in TopLevelTypes(space)) yield return inner;
                    break;
                case BaseTypeDeclarationSyntax or DelegateDeclarationSyntax:
                    yield return child;
                    break;
            }
    }

    public static bool IsTopLevelType(SyntaxNode node) =>
        node is BaseTypeDeclarationSyntax or DelegateDeclarationSyntax && node.Parent is BaseNamespaceDeclarationSyntax or CompilationUnitSyntax;

    public static int LineOf(SyntaxNode node) => node.SyntaxTree.GetLineSpan(node.Span).StartLinePosition.Line + 1;

    public static int LastLineOf(SyntaxNode node) => node.SyntaxTree.GetLineSpan(node.Span).EndLinePosition.Line + 1;

    /// <summary>The line where a declaration starts, at its doc comment or its first attribute.</summary>
    public static int FirstLineOf(SyntaxNode node)
    {
        var comment = node.GetLeadingTrivia().FirstOrDefault(trivia => trivia.HasStructure && trivia.GetStructure() is DocumentationCommentTriviaSyntax);
        return comment.HasStructure ? node.SyntaxTree.GetLineSpan(comment.FullSpan).StartLinePosition.Line + 1 : LineOf(node);
    }

    public static IEnumerable<INamedTypeSymbol> AllNested(INamedTypeSymbol type)
    {
        foreach (var nested in type.GetTypeMembers())
        {
            yield return nested;
            foreach (var inner in AllNested(nested)) yield return inner;
        }
    }
}
