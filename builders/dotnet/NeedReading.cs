using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

/// <summary>The calls of one file that a `[[need]]` entry may pick out, and those that may pass a path to a helper.</summary>
static class NeedReading
{
    public static CallSite[] Read(Repository repository, Profile profile, SemanticModel model, SyntaxNode root)
    {
        var entries = profile.Needs;
        if (entries.Count == 0) return [];
        var bases = new BaseValues(repository, profile, model);
        var chains = entries.Any(entry => entry.VerbCall is not null);
        var found = new List<CallSite>();
        foreach (var call in root.DescendantNodes().OfType<InvocationExpressionSyntax>())
        {
            if (Symbols.Called(model, call) is not { } method) continue;
            var receiver = ReceiverOf(call);
            var picked = Picked(entries, model, receiver, method);
            var called = Symbols.IsDeclaredInSource(method) ? FunctionId((method.ReducedFrom ?? method).OriginalDefinition) : null;
            if (picked.Length == 0 && called is null) continue;

            var enclosing = call.Ancestors().FirstOrDefault(node => node is BaseMethodDeclarationSyntax or LocalFunctionStatementSyntax);
            var function = enclosing is null ? null : model.GetDeclaredSymbol(enclosing) as IMethodSymbol;
            var arguments = Arguments(bases, model, call, method, function);
            if (picked.Length == 0 && arguments.All(argument => argument?.Template is null)) continue;

            var name = call.Expression switch
            {
                MemberAccessExpressionSyntax access => access.Name,
                MemberBindingExpressionSyntax binding => binding.Name,
                var other => (SyntaxNode)other,
            };
            found.Add(new CallSite(
                call.SpanStart, call.Span.Length, Symbols.LineOf(name), Symbols.HolderOf(model, call),
                function is null ? null : FunctionId(function.OriginalDefinition), called, method.ReducedFrom is null ? 0 : 1,
                InLoop(call), method.Name, picked, arguments, chains && picked.Length > 0 ? Chain(model, call) : [],
                picked.Length > 0 ? bases.Client(receiver) : null));
        }

        return found.ToArray();
    }

    /// <summary>A local function has no name that other files can write, so its place stands for it.</summary>
    static string? FunctionId(IMethodSymbol method) =>
        Symbols.Id(method) ?? (method.DeclaringSyntaxReferences.FirstOrDefault() is { } declared ? $"{declared.SyntaxTree.FilePath}:{declared.Span.Start}" : null);

    static ExpressionSyntax? ReceiverOf(InvocationExpressionSyntax call) => call.Expression switch
    {
        MemberAccessExpressionSyntax access => access.Expression,
        MemberBindingExpressionSyntax => call.Ancestors().OfType<ConditionalAccessExpressionSyntax>().FirstOrDefault()?.Expression,
        _ => null,
    };

    /// <summary>The entries whose receiver, function, methods and client the call meets, in declared order.</summary>
    static int[] Picked(List<NeedSpec> entries, SemanticModel model, ExpressionSyntax? receiver, IMethodSymbol method)
    {
        var type = receiver is null ? method.ContainingType
            : model.GetSymbolInfo(receiver).Symbol as INamedTypeSymbol ?? model.GetTypeInfo(receiver).Type ?? method.ContainingType;
        var client = entries.Any(entry => entry.Client is not null) && receiver is not null ? ClientName(model, receiver) : null;
        return Enumerable.Range(0, entries.Count).Where(index =>
        {
            var entry = entries[index];
            return (entry.Receiver is null || Symbols.IsOrDerivesFrom(type, [entry.Receiver]))
                && (entry.Function is null || entry.Function == method.Name)
                && (entry.Methods.Length == 0 || entry.Methods.Contains(method.Name))
                && (entry.Client is null || entry.Client == client);
        }).ToArray();
    }

    /// <summary>The name of the client that `CreateClient` made, also where a local keeps it.</summary>
    static string? ClientName(SemanticModel model, ExpressionSyntax receiver)
    {
        var made = model.GetSymbolInfo(receiver).Symbol is ILocalSymbol local ? Initializer(local, receiver.SyntaxTree) : receiver;
        return made is InvocationExpressionSyntax { ArgumentList.Arguments: [var first, ..] } call && Symbols.Called(model, call)?.Name == "CreateClient"
            ? model.GetConstantValue(first.Expression).Value as string
            : null;
    }

    static ExpressionSyntax? Initializer(ILocalSymbol local, SyntaxTree tree) =>
        local.DeclaringSyntaxReferences.FirstOrDefault()?.GetSyntax() is VariableDeclaratorSyntax { Initializer.Value: var value } && value.SyntaxTree == tree
            ? value
            : null;

    /// <summary>The arguments by the position of the parameter that each fills.</summary>
    static Argument?[] Arguments(BaseValues bases, SemanticModel model, InvocationExpressionSyntax call, IMethodSymbol method, IMethodSymbol? function)
    {
        var written = call.ArgumentList.Arguments;
        var placed = written.Select((argument, position) => (
            At: argument.NameColon?.Name.Identifier.ValueText is { } name && method.Parameters.FirstOrDefault(each => each.Name == name) is { } named
                ? named.Ordinal : position,
            argument.Expression)).ToList();
        var arguments = new Argument?[placed.Count == 0 ? 0 : placed.Max(each => each.At) + 1];
        foreach (var (at, expression) in placed)
            arguments[at] = new Argument(Template(bases, model, expression, function, []), Word(model, expression));
        return arguments;
    }

    /// <summary>The text of a constant, or the last name of a member, as in `HttpMethod.Post` and `"POST"`.</summary>
    static string? Word(SemanticModel model, ExpressionSyntax expression) =>
        model.GetConstantValue(expression).Value as string ?? expression switch
        {
            MemberAccessExpressionSyntax access => access.Name.Identifier.ValueText,
            IdentifierNameSyntax identifier => identifier.Identifier.ValueText,
            BaseObjectCreationExpressionSyntax { ArgumentList.Arguments: [var first] } => model.GetConstantValue(first.Expression).Value as string,
            _ => null,
        };

    static bool IsText(ITypeSymbol? type) => type?.SpecialType == SpecialType.System_String || type is { Name: "Uri", ContainingNamespace.Name: "System" };

    /// <summary>The text that an expression states, or null where it cannot be read.</summary>
    static Piece[]? Template(BaseValues bases, SemanticModel model, ExpressionSyntax expression, IMethodSymbol? function, HashSet<ISymbol> visited)
    {
        if (model.GetConstantValue(expression).Value is string constant) return [new Piece(constant, null)];
        switch (expression)
        {
            case ParenthesizedExpressionSyntax parenthesized:
                return Template(bases, model, parenthesized.Expression, function, visited);
            case PostfixUnaryExpressionSyntax suppressed when suppressed.IsKind(SyntaxKind.SuppressNullableWarningExpression):
                return Template(bases, model, suppressed.Operand, function, visited);
            case InterpolatedStringExpressionSyntax interpolated:
                return interpolated.Contents.SelectMany(part => part is InterpolatedStringTextSyntax text
                    ? [new Piece(text.TextToken.ValueText, null)]
                    : Hole(bases, model, ((InterpolationSyntax)part).Expression, function, visited)).ToArray();
            case BinaryExpressionSyntax sum when sum.IsKind(SyntaxKind.AddExpression) && IsText(model.GetTypeInfo(sum).Type):
                return [.. Hole(bases, model, sum.Left, function, visited), .. Hole(bases, model, sum.Right, function, visited)];
            case BaseObjectCreationExpressionSyntax { ArgumentList.Arguments: { Count: > 0 } arguments } creation
                when model.GetTypeInfo(creation).Type?.Name is "Uri" or "Regex":
                var first = arguments[0].Expression;
                if (arguments.Count < 2 || model.GetTypeInfo(first).Type?.Name != "Uri") return Template(bases, model, first, function, visited);
                var @base = model.GetSymbolInfo(first).Symbol?.Name;
                return Template(bases, model, arguments[1].Expression, function, visited) is { } relative
                    ? [new Piece(null, new Variable(null, @base, null, null, bases.Of(first))), .. relative]
                    : null;
            case InvocationExpressionSyntax { Expression: MemberAccessExpressionSyntax { Name.Identifier.ValueText: "ToString" } access, ArgumentList.Arguments.Count: 0 }:
                return Template(bases, model, access.Expression, function, visited);
            case IdentifierNameSyntax or MemberAccessExpressionSyntax when IsText(model.GetTypeInfo(expression).Type):
                return Named(bases, model, expression, function, visited) is { } variable ? [new Piece(null, variable)] : null;
            default:
                return null;
        }
    }

    /// <summary>A part of a longer text: what cannot be read there is filled at run time.</summary>
    static Piece[] Hole(BaseValues bases, SemanticModel model, ExpressionSyntax expression, IMethodSymbol? function, HashSet<ISymbol> visited)
    {
        if (model.GetConstantValue(expression) is { HasValue: true, Value: { } constant })
            return [new Piece(Convert.ToString(constant, System.Globalization.CultureInfo.InvariantCulture), null)];
        if (expression is IdentifierNameSyntax && Named(bases, model, expression, function, visited) is { } variable) return [new Piece(null, variable)];
        return Template(bases, model, expression, function, visited) ?? [new Piece(null, new Variable(null, null, null, null))];
    }

    static Variable? Named(BaseValues bases, SemanticModel model, ExpressionSyntax expression, IMethodSymbol? function, HashSet<ISymbol> visited)
    {
        var symbol = model.GetSymbolInfo(expression).Symbol;
        // Only a name that stands alone is shown in the address.
        var name = expression is IdentifierNameSyntax ? symbol?.Name : null;
        switch (symbol)
        {
            case IParameterSymbol parameter:
                var own = SymbolEqualityComparer.Default.Equals(parameter.ContainingSymbol, function);
                return new Variable(name, parameter.Name, own ? parameter.Ordinal : null, null);
            case ILocalSymbol local:
                var bound = visited.Add(local) && Initializer(local, expression.SyntaxTree) is { } value && !Assigned(model, local, value)
                    ? Template(bases, model, value, function, visited)
                    : null;
                visited.Remove(local);
                return new Variable(name, local.Name, null, bound, bases.Of(local));
            case IFieldSymbol or IPropertySymbol:
                return new Variable(name, symbol.Name, null, null, bases.Of(symbol));
            default:
                return null;
        }
    }

    static bool Assigned(SemanticModel model, ILocalSymbol local, ExpressionSyntax initializer) =>
        initializer.Ancestors().FirstOrDefault(node => node is MemberDeclarationSyntax)?.DescendantNodes().OfType<AssignmentExpressionSyntax>()
            .Any(assignment => SymbolEqualityComparer.Default.Equals(model.GetSymbolInfo(assignment.Left).Symbol, local)) == true;

    static bool InLoop(SyntaxNode call)
    {
        for (var node = call; node.Parent is { } parent and not MemberDeclarationSyntax; node = parent)
            if (parent is WhileStatementSyntax or DoStatementSyntax
                || parent is CommonForEachStatementSyntax each && node == each.Statement
                || parent is ForStatementSyntax counted && (node == counted.Statement || node == counted.Condition))
                return true;
        return false;
    }

    /// <summary>The method calls of the chain that the call stands in, with their first arguments.</summary>
    static ChainCall[] Chain(SemanticModel model, InvocationExpressionSyntax call)
    {
        SyntaxNode top = call;
        while (top.Parent is MemberAccessExpressionSyntax { Parent: InvocationExpressionSyntax outer } access && access.Expression == top)
            top = outer;
        var found = new List<ChainCall>();
        for (var node = top as ExpressionSyntax; node is InvocationExpressionSyntax { Expression: MemberAccessExpressionSyntax member } link; node = member.Expression)
            found.Add(new ChainCall(member.Name.Identifier.ValueText,
                link.ArgumentList.Arguments is [var first, ..] ? Word(model, first.Expression) : null));
        return found.ToArray();
    }
}
