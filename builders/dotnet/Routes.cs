using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

sealed record Offer(Unit Unit, string Route, string File, int Line);

/// <summary>The routes of minimal APIs: the offers, and the names that register them.</summary>
sealed class Routes
{
    static readonly Dictionary<string, string> Verbs = new()
    {
        ["MapGet"] = "GET",
        ["MapPost"] = "POST",
        ["MapPut"] = "PUT",
        ["MapPatch"] = "PATCH",
        ["MapDelete"] = "DELETE",
    };

    readonly Repository repository;
    readonly Units units;
    readonly Dictionary<SyntaxTree, SemanticModel> models;
    // The calls of the area by the method they call, so that a parameter's value is read where it is passed.
    readonly Dictionary<ISymbol, List<(InvocationExpressionSyntax Call, IMethodSymbol Method)>> calls = new(SymbolEqualityComparer.Default);

    public List<Offer> Offers { get; } = [];
    public HashSet<SyntaxNode> Registering { get; } = [];

    public Routes(Repository repository, Units units, List<CodeFile> files)
    {
        this.repository = repository;
        this.units = units;
        models = files.ToDictionary(file => file.Tree, file => file.Model);
        var area = files.Where(file => file.InArea).ToList();
        var found = new List<(CodeFile File, InvocationExpressionSyntax Call, IMethodSymbol Method)>();
        foreach (var file in area)
            foreach (var call in file.Tree.GetRoot().DescendantNodes().OfType<InvocationExpressionSyntax>())
                if (Symbols.Called(file.Model, call) is { } method)
                {
                    found.Add((file, call, method));
                    var definition = Definition(method);
                    if (!calls.TryGetValue(definition, out var list)) calls[definition] = list = [];
                    list.Add((call, method));
                }

        foreach (var (file, call, method) in found)
        {
            if (IsRouting(method) && (Verbs.ContainsKey(method.Name) || method.Name == "MapMethods")) Read(file, call, method);
            else if (Symbols.IsDeclaredInSource(method) && method.ContainingType.TypeKind != TypeKind.Interface) ReadPassedGroup(file, call, method);
        }
    }

    static IMethodSymbol Definition(IMethodSymbol method) => (method.ReducedFrom ?? method).OriginalDefinition;

    static bool IsRouting(IMethodSymbol method) =>
        method.ContainingNamespace.ToDisplayString().StartsWith("Microsoft.AspNetCore", StringComparison.Ordinal);

    static ExpressionSyntax? Argument(InvocationExpressionSyntax call, string name, int position) =>
        (call.ArgumentList.Arguments.FirstOrDefault(argument => argument.NameColon?.Name.Identifier.Text == name)
            ?? (position < call.ArgumentList.Arguments.Count ? call.ArgumentList.Arguments[position] : null))?.Expression;

    static ExpressionSyntax? Receiver(InvocationExpressionSyntax call) => (call.Expression as MemberAccessExpressionSyntax)?.Expression;

    void Read(CodeFile file, InvocationExpressionSyntax call, IMethodSymbol method)
    {
        if (method.ReducedFrom is null || Receiver(call) is not { } receiver) return;
        var listed = method.Name == "MapMethods";
        if (Argument(call, "pattern", 0) is not { } pattern || Argument(call, "handler", listed ? 2 : 1) is not { } handler) return;
        var prefixes = Prefixes(receiver, file.Model, []);

        var offering = units.Holding(file, call);
        var (handled, name) = Handler(file.Model, handler);
        if (handled is not null)
        {
            var declared = handled.DeclaringSyntaxReferences.Length > 0
                ? repository.Relative(handled.DeclaringSyntaxReferences[0].SyntaxTree.FilePath)
                : null;
            Register(name!);
            offering = declared is not null && repository.InArea(declared) ? units.OfType(handled.ContainingType, declared) : null;
        }

        if (offering is null || file.Model.GetConstantValue(pattern).Value is not string route) return;
        var verbs = listed ? Methods(file.Model, Argument(call, "httpMethods", 1)) : [Verbs[method.Name]];
        foreach (var prefix in prefixes)
            if (Address(prefix, route) is { } address)
                foreach (var verb in verbs)
                    Offers.Add(new Offer(offering, $"{verb} {address}", file.Path, Symbols.LineOf(call)));
    }

    /// <summary>The method that a handler names, when it is one and not a lambda.</summary>
    static (IMethodSymbol? Method, SyntaxNode? Name) Handler(SemanticModel model, ExpressionSyntax expression)
    {
        while (expression is CastExpressionSyntax or ParenthesizedExpressionSyntax)
            expression = expression is CastExpressionSyntax cast ? cast.Expression : ((ParenthesizedExpressionSyntax)expression).Expression;
        var name = expression switch
        {
            MemberAccessExpressionSyntax access => access.Name,
            SimpleNameSyntax simple => simple,
            _ => null,
        };
        if (name is null) return (null, null);
        var info = model.GetSymbolInfo(expression);
        return (info.Symbol ?? info.CandidateSymbols.FirstOrDefault()) is IMethodSymbol { MethodKind: MethodKind.Ordinary or MethodKind.ReducedExtension } method
            ? (Definition(method), name)
            : (null, null);
    }

    /// <summary>The name and the types that qualify it: one reference, which registers.</summary>
    void Register(SyntaxNode name)
    {
        var whole = name.Parent is MemberAccessExpressionSyntax access && access.Name == name ? access : name;
        foreach (var part in whole.DescendantNodesAndSelf().OfType<SimpleNameSyntax>())
            if (models[part.SyntaxTree].GetSymbolInfo(part).Symbol is null or INamedTypeSymbol or IMethodSymbol)
                Registering.Add(part);
    }

    void ReadPassedGroup(CodeFile file, InvocationExpressionSyntax call, IMethodSymbol method)
    {
        var passed = call.ArgumentList.Arguments.Select(argument => argument.Expression).ToList();
        if (method.ReducedFrom is not null && Receiver(call) is { } receiver) passed.Add(receiver);
        if (!passed.Any(expression => IsRouteBuilder(file.Model.GetTypeInfo(expression).Type) && Prefixes(expression, file.Model, []).Any(prefix => prefix != "")))
            return;
        var name = call.Expression switch
        {
            MemberAccessExpressionSyntax access => access.Name,
            SimpleNameSyntax simple => simple,
            _ => null,
        };
        if (name is null) return;
        // The receiver of an extension method is the group and no part of the reference.
        if (method.ReducedFrom is not null) Registering.Add(name);
        else Register(name);
    }

    static bool IsRouteBuilder(ITypeSymbol? type) =>
        Symbols.IsOrDerivesFrom(type, ["Microsoft.AspNetCore.Routing.IEndpointRouteBuilder"]);

    /// <summary>The prefixes that the group of an expression may have. None where a prefix is not written as a constant.</summary>
    HashSet<string> Prefixes(ExpressionSyntax expression, SemanticModel model, HashSet<SyntaxNode> visited)
    {
        if (!visited.Add(expression)) return [];
        switch (expression)
        {
            case ParenthesizedExpressionSyntax parenthesized:
                return Prefixes(parenthesized.Expression, model, visited);
            case InvocationExpressionSyntax call when Receiver(call) is { } receiver && Symbols.Called(model, call) is { } method:
                if (method.Name != "MapGroup" || !IsRouting(method))
                    return IsRouteBuilder(method.ReturnType) || method.ReturnType.Name.EndsWith("Builder", StringComparison.Ordinal) ? Prefixes(receiver, model, visited) : [""];
                if (Argument(call, "prefix", 0) is not { } argument || model.GetConstantValue(argument).Value is not string prefix) return [];
                return Prefixes(receiver, model, visited).Select(outer => Join(outer, prefix)).ToHashSet();
            case IdentifierNameSyntax when model.GetSymbolInfo(expression).Symbol is ILocalSymbol local:
                return local.DeclaringSyntaxReferences.FirstOrDefault()?.GetSyntax() is VariableDeclaratorSyntax { Initializer.Value: { } value }
                    ? Prefixes(value, models[value.SyntaxTree], visited)
                    : [""];
            case IdentifierNameSyntax when model.GetSymbolInfo(expression).Symbol is IParameterSymbol { ContainingSymbol: IMethodSymbol owner } parameter:
                return OfParameter(owner, parameter, visited);
            default:
                return [""];
        }
    }

    HashSet<string> OfParameter(IMethodSymbol owner, IParameterSymbol parameter, HashSet<SyntaxNode> visited)
    {
        // A call of an interface member is a call of every method that implements it.
        var called = new List<ISymbol> { Definition(owner) };
        foreach (var face in owner.ContainingType.AllInterfaces)
            foreach (var member in face.GetMembers().OfType<IMethodSymbol>())
                if (SymbolEqualityComparer.Default.Equals(owner.ContainingType.FindImplementationForInterfaceMember(member), owner))
                    called.Add(member.OriginalDefinition);

        var prefixes = new HashSet<string>();
        var passed = false;
        foreach (var method in called)
            foreach (var (call, used) in calls.GetValueOrDefault(method) ?? [])
            {
                var reduced = used.ReducedFrom is not null;
                var position = parameter.Ordinal - (reduced ? 1 : 0);
                var argument = reduced && parameter.Ordinal == 0 ? Receiver(call) : Argument(call, parameter.Name, position);
                if (argument is null) continue;
                passed = true;
                prefixes.UnionWith(Prefixes(argument, models[argument.SyntaxTree], [.. visited]));
            }

        return passed ? prefixes : [""];
    }

    static string Join(string prefix, string route)
    {
        var joined = "/" + string.Join('/', new[] { prefix, route }.Select(part => part.Trim('/')).Where(part => part != ""));
        return joined;
    }

    /// <summary>The path without the constraints of its parameters, or null for a catch-all parameter.</summary>
    static string? Address(string prefix, string route)
    {
        var path = Join(prefix, route);
        var text = new System.Text.StringBuilder();
        for (var i = 0; i < path.Length; i++)
        {
            if (path[i] != '{')
            {
                text.Append(path[i]);
                continue;
            }

            var depth = 0;
            var end = i;
            for (; end < path.Length; end++)
            {
                if (path[end] == '{') depth++;
                else if (path[end] == '}' && --depth == 0) break;
            }

            var inside = path[(i + 1)..Math.Min(end, path.Length)];
            if (inside.StartsWith('*')) return null;
            var stop = inside.IndexOfAny([':', '=', '?']);
            text.Append('{').Append(stop < 0 ? inside : inside[..stop]).Append('}');
            i = end;
        }

        return text.ToString();
    }

    static string[] Methods(SemanticModel model, ExpressionSyntax? expression)
    {
        if (expression is null) return [];
        var written = expression switch
        {
            ArrayCreationExpressionSyntax { Initializer: { } initializer } => initializer.Expressions,
            ImplicitArrayCreationExpressionSyntax { Initializer: var initializer } => initializer.Expressions,
            CollectionExpressionSyntax collection => SyntaxFactory.SeparatedList(collection.Elements.OfType<ExpressionElementSyntax>().Select(element => element.Expression)),
            _ => default,
        };
        return written.Select(each => model.GetConstantValue(each).Value as string
                ?? (model.GetSymbolInfo(each).Symbol is { ContainingType.Name: "HttpMethods" } known ? known.Name.ToUpperInvariant() : null))
            .OfType<string>().ToArray();
    }
}
