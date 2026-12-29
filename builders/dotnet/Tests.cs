using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

sealed record Test(Unit Unit, string File, int FirstLine, int LastLine, List<Target> References);

/// <summary>Each test of the area with what its own method reaches, also through the methods of its unit that it calls.</summary>
sealed class Tests(Units units, References references, List<CodeFile> files)
{
    static readonly string[] TestAttributes = ["Xunit.FactAttribute"];
    readonly Dictionary<SyntaxTree, CodeFile> byTree = files.ToDictionary(file => file.Tree);

    public IEnumerable<Test> Read()
    {
        foreach (var file in files.Where(file => file.InArea))
            foreach (var method in file.Tree.GetRoot().DescendantNodes().OfType<MethodDeclarationSyntax>())
            {
                if (file.Model.GetDeclaredSymbol(method) is not { } symbol
                    || !symbol.GetAttributes().Any(attribute => attribute.AttributeClass is { } used && Symbols.IsOrDerivesFrom(used, TestAttributes))
                    || units.Holding(file, method) is not { } unit) continue;
                yield return new Test(unit, file.Path, Symbols.FirstLineOf(method), Symbols.LastLineOf(method), Reached(file, method, unit));
            }
    }

    List<Target> Reached(CodeFile file, MethodDeclarationSyntax method, Unit own)
    {
        var found = new Dictionary<(string?, string?, int, string?), Target>();
        var queue = new Queue<SyntaxNode>([method]);
        var visited = new HashSet<SyntaxNode> { method };
        while (queue.TryDequeue(out var node))
        {
            if (!byTree.TryGetValue(node.SyntaxTree, out var source)) continue;
            foreach (var (_, symbol) in References.Names(source.Model, node))
            {
                if (references.Resolve(symbol) is not { } target) continue;
                if (target.Unit != own)
                {
                    found.TryAdd(target.Identity, target);
                    continue;
                }

                if (target.Member is null && target.Symbol is not IMethodSymbol) continue;
                foreach (var reference in target.Symbol.DeclaringSyntaxReferences)
                    if (reference.GetSyntax() is var declaration && visited.Add(declaration))
                        queue.Enqueue(declaration);
            }
        }

        // The members of a unit or file stand before the bare type, which says less.
        return found.Values.OrderBy(target => target.Unit?.Name ?? target.ToFile, StringComparer.Ordinal).ThenBy(target => target.Member is null)
            .ThenBy(target => target.Member, StringComparer.Ordinal).ToList();
    }
}
