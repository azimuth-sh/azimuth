using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

/// <summary>The calls of one file that add routes, and the groups that it passes on.</summary>
sealed class RouteReading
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
    readonly SemanticModel model;
    readonly List<RouteCall> calls = [];
    readonly List<PassedGroup> groups = [];
    readonly List<PassedPrefix> prefixes = [];

    RouteReading(Repository repository, SemanticModel model)
    {
        this.repository = repository;
        this.model = model;
    }

    public static (RouteCall[] Calls, PassedGroup[] Groups, PassedPrefix[] Prefixes) Read(Repository repository, SemanticModel model, SyntaxNode root)
    {
        var reading = new RouteReading(repository, model);
        foreach (var call in root.DescendantNodes().OfType<InvocationExpressionSyntax>())
        {
            if (Symbols.Called(model, call) is not { } method) continue;
            reading.ReadArguments(call, method);
            if (IsRouting(method) && (Verbs.ContainsKey(method.Name) || method.Name == "MapMethods")) reading.ReadRoute(call, method);
            else if (Symbols.IsDeclaredInSource(method) && method.ContainingType.TypeKind != TypeKind.Interface) reading.ReadPassedGroup(call, method);
        }

        return (reading.calls.ToArray(), reading.groups.ToArray(), reading.prefixes.ToArray());
    }

    static IMethodSymbol Definition(IMethodSymbol method) => (method.ReducedFrom ?? method).OriginalDefinition;

    static bool IsRouting(IMethodSymbol method) =>
        method.ContainingNamespace.ToDisplayString().StartsWith("Microsoft.AspNetCore", StringComparison.Ordinal);

    static ExpressionSyntax? Argument(InvocationExpressionSyntax call, string name, int position) =>
        (call.ArgumentList.Arguments.FirstOrDefault(argument => argument.NameColon?.Name.Identifier.Text == name)
            ?? (position < call.ArgumentList.Arguments.Count ? call.ArgumentList.Arguments[position] : null))?.Expression;

    static ExpressionSyntax? Receiver(InvocationExpressionSyntax call) => (call.Expression as MemberAccessExpressionSyntax)?.Expression;

    /// <summary>The prefixes that this call gives to the parameters that may take a group.</summary>
    void ReadArguments(InvocationExpressionSyntax call, IMethodSymbol method)
    {
        if (!Symbols.IsDeclaredInSource(method)) return;
        var definition = Definition(method);
        if (Symbols.Id(definition) is not { } id) return;
        var reduced = method.ReducedFrom is not null;
        foreach (var parameter in definition.Parameters)
        {
            if (parameter.Type is not ITypeParameterSymbol && !IsRouteBuilder(parameter.Type) && !parameter.Type.Name.EndsWith("Builder", StringComparison.Ordinal)) continue;
            var argument = reduced && parameter.Ordinal == 0 ? Receiver(call) : Argument(call, parameter.Name, parameter.Ordinal - (reduced ? 1 : 0));
            if (argument is not null) prefixes.Add(new PassedPrefix(id, parameter.Ordinal, PrefixOf(argument, [])));
        }
    }

    void ReadRoute(InvocationExpressionSyntax call, IMethodSymbol method)
    {
        if (method.ReducedFrom is null || Receiver(call) is not { } receiver) return;
        var listed = method.Name == "MapMethods";
        if (Argument(call, "pattern", 0) is not { } pattern || Argument(call, "handler", listed ? 2 : 1) is not { } handler) return;
        var (handled, name) = Handler(handler);
        var declared = handled?.DeclaringSyntaxReferences.Length > 0 ? repository.Relative(handled.DeclaringSyntaxReferences[0].SyntaxTree.FilePath) : null;
        calls.Add(new RouteCall(
            Symbols.LineOf(call), Symbols.HolderOf(model, call), model.GetConstantValue(pattern).Value as string,
            listed ? Methods(model, Argument(call, "httpMethods", 1)) : [Verbs[method.Name]],
            PrefixOf(receiver, []), handled is not null, declared,
            handled is null ? null : Symbols.Key(Symbols.Top(handled.ContainingType)),
            name is null ? [] : Registered(name)));
    }

    /// <summary>The method that a handler names, when it is one and not a lambda.</summary>
    (IMethodSymbol? Method, SyntaxNode? Name) Handler(ExpressionSyntax expression)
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

    static Span SpanOf(SyntaxNode node) => new(node.SpanStart, node.Span.Length);

    /// <summary>The name and the types that qualify it: one reference, which registers.</summary>
    Span[] Registered(SyntaxNode name)
    {
        var whole = name.Parent is MemberAccessExpressionSyntax access && access.Name == name ? access : name;
        return whole.DescendantNodesAndSelf().OfType<SimpleNameSyntax>()
            .Where(part => model.GetSymbolInfo(part).Symbol is null or INamedTypeSymbol or IMethodSymbol)
            .Select(SpanOf).ToArray();
    }

    void ReadPassedGroup(InvocationExpressionSyntax call, IMethodSymbol method)
    {
        var expressions = call.ArgumentList.Arguments.Select(argument => argument.Expression).ToList();
        if (method.ReducedFrom is not null && Receiver(call) is { } receiver) expressions.Add(receiver);
        var passed = expressions.Where(expression => IsRouteBuilder(model.GetTypeInfo(expression).Type))
            .Select(expression => PrefixOf(expression, [])).ToArray();
        if (passed.Length == 0) return;
        var name = call.Expression switch
        {
            MemberAccessExpressionSyntax access => access.Name,
            SimpleNameSyntax simple => simple,
            _ => null,
        };
        if (name is null) return;
        // The receiver of an extension method is the group and no part of the reference.
        groups.Add(new PassedGroup(passed, method.ReducedFrom is not null ? [SpanOf(name)] : Registered(name)));
    }

    static bool IsRouteBuilder(ITypeSymbol? type) =>
        Symbols.IsOrDerivesFrom(type, ["Microsoft.AspNetCore.Routing.IEndpointRouteBuilder"]);

    static readonly Prefix Unprefixed = new([""]);
    static readonly Prefix Unknown = new([]);

    /// <summary>The prefixes that the group of an expression may have. None where a prefix is not written as a constant.</summary>
    Prefix PrefixOf(ExpressionSyntax expression, HashSet<SyntaxNode> visited)
    {
        if (!visited.Add(expression)) return Unknown;
        switch (expression)
        {
            case ParenthesizedExpressionSyntax parenthesized:
                return PrefixOf(parenthesized.Expression, visited);
            case InvocationExpressionSyntax call when Receiver(call) is { } receiver && Symbols.Called(model, call) is { } method:
                if (method.Name != "MapGroup" || !IsRouting(method))
                    return IsRouteBuilder(method.ReturnType) || method.ReturnType.Name.EndsWith("Builder", StringComparison.Ordinal) ? PrefixOf(receiver, visited) : Unprefixed;
                if (Argument(call, "prefix", 0) is not { } argument || model.GetConstantValue(argument).Value is not string prefix) return Unknown;
                return new Prefix(null, Group: prefix, Inner: PrefixOf(receiver, visited));
            case IdentifierNameSyntax when model.GetSymbolInfo(expression).Symbol is ILocalSymbol local:
                return local.DeclaringSyntaxReferences.FirstOrDefault()?.GetSyntax() is VariableDeclaratorSyntax { Initializer.Value: { } value }
                    && value.SyntaxTree == expression.SyntaxTree
                    ? PrefixOf(value, visited)
                    : Unprefixed;
            case IdentifierNameSyntax when model.GetSymbolInfo(expression).Symbol is IParameterSymbol { ContainingSymbol: IMethodSymbol owner } parameter:
                return OfParameter(owner, parameter);
            default:
                return Unprefixed;
        }
    }

    static Prefix OfParameter(IMethodSymbol owner, IParameterSymbol parameter)
    {
        // A call of an interface member is a call of every method that implements it.
        var called = new List<IMethodSymbol> { Definition(owner) };
        foreach (var face in owner.ContainingType.AllInterfaces)
            foreach (var member in face.GetMembers().OfType<IMethodSymbol>())
                if (SymbolEqualityComparer.Default.Equals(owner.ContainingType.FindImplementationForInterfaceMember(member), owner))
                    called.Add(member.OriginalDefinition);
        return new Prefix(null, Methods: called.Select(Symbols.Id).OfType<string>().ToArray(), Ordinal: parameter.Ordinal);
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

sealed record Offer(Unit Unit, string Route, string File, int Line);

/// <summary>The routes of minimal APIs: the offers, and the names that register them.</summary>
sealed class Routes
{
    readonly ILookup<(string Method, int Ordinal), Prefix> passed;

    public List<Offer> Offers { get; } = [];
    public HashSet<(string File, Span Name)> Registering { get; } = [];

    public Routes(Repository repository, Units units, List<FileRecord> area)
    {
        passed = area.SelectMany(file => file.Prefixes).ToLookup(each => (each.Method, each.Ordinal), each => each.Prefix);
        foreach (var file in area)
        {
            foreach (var call in file.Routes)
            {
                var offering = units.Holding(file.Path, call.Holder);
                if (call.Handled)
                {
                    foreach (var name in call.Registers) Registering.Add((file.Path, name));
                    offering = call.HandlerFile is { } declared && repository.InArea(declared) ? units.OfType(call.HandlerKey!, declared) : null;
                }

                if (offering is null || call.Pattern is not { } route) continue;
                foreach (var prefix in Prefixes(call.Receiver, []))
                    if (Address(prefix, route) is { } address)
                        foreach (var verb in call.Verbs)
                            Offers.Add(new Offer(offering, $"{verb} {address}", file.Path, call.Line));
            }

            foreach (var group in file.Groups.Where(group => group.Passed.Any(each => Prefixes(each, []).Any(prefix => prefix != ""))))
                foreach (var name in group.Registers)
                    Registering.Add((file.Path, name));
        }
    }

    HashSet<string> Prefixes(Prefix prefix, HashSet<Prefix> visited)
    {
        if (prefix.Fixed is { } written) return [.. written];
        if (prefix.Group is { } group) return Prefixes(prefix.Inner!, visited).Select(outer => Join(outer, group)).ToHashSet();
        var given = prefix.Methods!.SelectMany(method => passed[(method, prefix.Ordinal)]).ToList();
        if (given.Count == 0) return [""];
        var found = new HashSet<string>();
        foreach (var each in given)
            if (!visited.Contains(each))
                found.UnionWith(Prefixes(each, [.. visited, each]));
        return found;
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
}
