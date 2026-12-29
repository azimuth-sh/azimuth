using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

static class TestReading
{
    static readonly string[] TestAttributes = ["Xunit.FactAttribute"];

    public static TestMethod[] Read(SemanticModel model, SyntaxNode root) =>
        root.DescendantNodes().OfType<MethodDeclarationSyntax>()
            .Where(method => model.GetDeclaredSymbol(method) is { } symbol
                && symbol.GetAttributes().Any(attribute => attribute.AttributeClass is { } used && Symbols.IsOrDerivesFrom(used, TestAttributes)))
            .Select(method => new TestMethod(Symbols.HolderOf(model, method), Symbols.FirstLineOf(method), Symbols.LastLineOf(method), method.SpanStart, method.Span.Length))
            .ToArray();
}

/// <summary>`Spans` are the code that the test reaches within its own unit, the test's method first.</summary>
sealed record Test(Unit Unit, string File, int FirstLine, int LastLine, List<Target> References, HashSet<(string File, int Start, int Length)> Spans);

/// <summary>Each test of the area with what its own method reaches, also through the methods of its unit that it calls.</summary>
sealed class Tests(Units units, References references, Members members)
{
    public IEnumerable<Test> Read(List<FileRecord> area)
    {
        foreach (var file in area)
            foreach (var method in file.Tests)
                if (units.Holding(file.Path, method.Holder) is { } unit)
                {
                    var (reached, spans) = Reached(file, method, unit);
                    yield return new Test(unit, file.Path, method.FirstLine, method.LastLine, reached, spans);
                }
    }

    (List<Target>, HashSet<(string, int, int)>) Reached(FileRecord file, TestMethod method, Unit own)
    {
        var found = new Dictionary<(string?, string?, int, string?), Target>();
        var queue = new Queue<(FileRecord File, int Start, int Length)>([(file, method.Start, method.Length)]);
        var visited = new HashSet<(string, int, int)> { (file.Path, method.Start, method.Length) };
        while (queue.TryDequeue(out var node))
            foreach (var reference in Members.References(node.File, node.Start, node.Length))
            {
                if (references.Resolve(reference.To) is not { } target) continue;
                if (target.Unit != own)
                {
                    found.TryAdd(target.Identity, target);
                    continue;
                }

                if (target.Member is null && !target.IsMethod) continue;
                foreach (var (source, declaration) in members.Declarations(target.Symbol))
                    if (visited.Add((source.Path, declaration.Start, declaration.Length)))
                        queue.Enqueue((source, declaration.Start, declaration.Length));
            }

        // The members of a unit or file stand before the bare type, which says less.
        return (found.Values.OrderBy(target => target.Unit?.Name ?? target.ToFile, StringComparer.Ordinal).ThenBy(target => target.Member is null)
            .ThenBy(target => target.Member, StringComparer.Ordinal).ToList(), visited);
    }
}
