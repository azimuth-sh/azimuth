using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

static class StartUpReading
{
    public static Invocation[] Invocations(SemanticModel model, SyntaxNode root)
    {
        var found = new List<Invocation>();
        foreach (var call in root.DescendantNodes().OfType<InvocationExpressionSyntax>())
        {
            if (Symbols.Called(model, call) is not { } method) continue;
            if (method.TypeArguments.Length == 0 && !Symbols.IsDeclaredInSource(method)) continue;
            if (Symbols.Id((method.ReducedFrom ?? method).OriginalDefinition) is not { } definition) continue;
            var first = method.TypeArguments is [INamedTypeSymbol one, ..] ? Symbols.Key(one) : null;
            var second = method.TypeArguments is [_, INamedTypeSymbol two] ? Symbols.Key(two) : null;
            found.Add(new Invocation(call.SpanStart, call.Span.Length, definition, method.Name, first, second));
        }

        return found.ToArray();
    }

    public static Span[] MainMethods(SemanticModel model, SyntaxNode root) =>
        root.DescendantNodes().OfType<MethodDeclarationSyntax>()
            .Where(method => method.Identifier.Text == "Main" && model.GetDeclaredSymbol(method) is { IsStatic: true })
            .Select(method => new Span(method.SpanStart, method.Span.Length)).ToArray();
}

/// <summary>What the start-up code runs and binds, read from the entry points of the area and the methods they call.</summary>
sealed class StartUp
{
    readonly HashSet<string> run = [];
    readonly HashSet<string> options = [];
    readonly Dictionary<string, List<string>> implementations = [];

    /// <summary>
    /// A file of a `global` kind, a file of top-level statements and a `Main` method are the entry points.
    /// A library area has none, because only a component starts.
    /// </summary>
    public StartUp(Profile profile, Repository repository, List<FileRecord> files, Members members)
    {
        var global = profile.Kinds.Where(kind => kind.Role == "global" && kind.MatchesByPathAlone).ToList();
        var queue = new Queue<(FileRecord File, int Start, int Length)>();
        foreach (var file in files.Where(file => !repository.AreaIsLibrary && repository.InArea(file.Path)))
            if (file.TopLevelStatements || global.Any(kind => kind.TryMatchPath(file.Path, out _))) queue.Enqueue((file, 0, int.MaxValue));
            else foreach (var main in file.MainMethods) queue.Enqueue((file, main.Start, main.Length));

        var visited = new HashSet<(string, int, int)>();
        while (queue.TryDequeue(out var node))
        {
            if (!visited.Add((node.File.Path, node.Start, node.Length))) continue;
            foreach (var call in node.File.Invocations.Where(call => Members.Within(call.Start, call.Length, node.Start, node.Length)))
            {
                Read(call);
                foreach (var (file, declaration) in members.Declarations(call.Definition)) queue.Enqueue((file, declaration.Start, declaration.Length));
            }
        }

        foreach (var resolved in run.ToList())
            if (implementations.TryGetValue(resolved, out var registered))
                run.UnionWith(registered);
    }

    void Read(Invocation call)
    {
        if (call.First is not { } name) return;
        if (call.Method is "Configure" or "AddOptions" or "BindConfiguration") options.Add(name);
        if (call.Method is "UseMiddleware" or "AddHostedService" or "GetRequiredService" or "GetService") run.Add(name);
        if (call.Method.StartsWith("Add", StringComparison.Ordinal) && call.Second is { } implementation)
        {
            if (!implementations.TryGetValue(name, out var list)) implementations[name] = list = [];
            list.Add(implementation);
        }
    }

    public bool Runs(string type) => run.Contains(type);

    public bool BindsAsOptions(string type) => options.Contains(type);
}
