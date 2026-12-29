using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

/// <summary>What the start-up code runs and binds, read from the entry points of the area and the methods they call.</summary>
sealed class StartUp
{
    readonly HashSet<string> run = [];
    readonly HashSet<string> options = [];
    readonly Dictionary<string, List<string>> implementations = [];

    public StartUp(Profile profile, List<CodeFile> files)
    {
        var models = files.ToDictionary(file => file.Tree, file => file.Model);
        var kinds = profile.Kinds.Where(kind => kind.Role == "global" && kind.MatchesByPathAlone).ToList();
        var queue = new Queue<SyntaxNode>(files.Where(file => file.InArea).SelectMany(file => EntryPoints(file, kinds)));
        var visited = new HashSet<SyntaxNode>();
        while (queue.TryDequeue(out var node))
        {
            if (!visited.Add(node) || !models.TryGetValue(node.SyntaxTree, out var model)) continue;
            foreach (var call in node.DescendantNodes().OfType<InvocationExpressionSyntax>())
            {
                if (Symbols.Called(model, call) is not { } method) continue;
                Read(method);
                var definition = (method.ReducedFrom ?? method).OriginalDefinition;
                foreach (var declaration in definition.DeclaringSyntaxReferences) queue.Enqueue(declaration.GetSyntax());
            }
        }

        foreach (var resolved in run.ToList())
            if (implementations.TryGetValue(resolved, out var registered))
                run.UnionWith(registered);
    }

    /// <summary>A file of a `global` kind, a file of top-level statements, or a `Main` method.</summary>
    static IEnumerable<SyntaxNode> EntryPoints(CodeFile file, List<Kind> global)
    {
        var root = file.Tree.GetRoot();
        if (global.Any(kind => kind.TryMatchPath(file.Path, out _)) || root.ChildNodes().OfType<GlobalStatementSyntax>().Any()) return [root];
        return root.DescendantNodes().OfType<MethodDeclarationSyntax>()
            .Where(method => method.Identifier.Text == "Main" && file.Model.GetDeclaredSymbol(method) is { IsStatic: true });
    }

    void Read(IMethodSymbol method)
    {
        if (method.TypeArguments is not [INamedTypeSymbol first, ..]) return;
        var name = Symbols.Key(first);
        if (method.Name is "Configure" or "AddOptions" or "BindConfiguration") options.Add(name);
        if (method.Name is "UseMiddleware" or "AddHostedService" or "GetRequiredService" or "GetService") run.Add(name);
        if (method.Name.StartsWith("Add", StringComparison.Ordinal) && method.TypeArguments is [_, INamedTypeSymbol implementation])
        {
            if (!implementations.TryGetValue(name, out var list)) implementations[name] = list = [];
            list.Add(Symbols.Key(implementation));
        }
    }

    public bool Runs(INamedTypeSymbol type) => run.Contains(Symbols.Key(type));

    public bool BindsAsOptions(INamedTypeSymbol type) => options.Contains(Symbols.Key(type));
}
