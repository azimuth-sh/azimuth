using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

/// <summary>The places of one file that the `[[fact]]` entries of the profile pick out.</summary>
static class FactReading
{
    /// <summary>A call, a creation, a declaration, a member or a statement as the columns describe it.</summary>
    sealed class Site
    {
        public IMethodSymbol? Method;
        public ITypeSymbol? CreatedType;
        public ArgumentListSyntax? Arguments;
        public ITypeSymbol? Receiver;
        public ExpressionSyntax? ReceiverExpression;
        public string? Member, MemberType;
        public INamedTypeSymbol? Declared;
    }

    public static FactSite[] Read(Repository repository, List<FactSpec> specs, SemanticModel model, SyntaxNode root)
    {
        var found = new List<FactSite>();
        if (specs.Count == 0) return [];
        foreach (var node in root.DescendantNodesAndSelf())
        {
            var site = SiteOf(model, node);
            foreach (var spec in specs)
                foreach (var selection in spec.Select)
                    foreach (var (at, picked) in Selected(repository, model, selection, node, site))
                        found.Add(new FactSite(spec.Name, selection.InRole, selection.NestedInKind, LineOf(at), Symbols.HolderOf(model, at), Columns(spec, picked, model)));
        }

        return found.ToArray();
    }

    static int LineOf(SyntaxNode node) =>
        node is BaseTypeDeclarationSyntax type ? node.SyntaxTree.GetLineSpan(type.Identifier.Span).StartLinePosition.Line + 1 : Symbols.LineOf(node);

    static Site? SiteOf(SemanticModel model, SyntaxNode node) => node switch
    {
        InvocationExpressionSyntax call when Symbols.Called(model, call) is { } method => CallSite(model, call, method),
        BaseObjectCreationExpressionSyntax creation when Symbols.Called(model, creation) is { } constructor =>
            new Site { Method = constructor, Arguments = creation.ArgumentList, CreatedType = model.GetTypeInfo(creation).Type },
        _ => null,
    };

    /// <summary>The receiver of a static call is its type, and that of an extension method is its first argument.</summary>
    static Site CallSite(SemanticModel model, InvocationExpressionSyntax call, IMethodSymbol method)
    {
        var expression = call.Expression switch
        {
            MemberAccessExpressionSyntax access => access.Expression,
            MemberBindingExpressionSyntax => call.Ancestors().OfType<ConditionalAccessExpressionSyntax>().FirstOrDefault()?.Expression,
            _ => null,
        };
        var receiver = expression is null ? method.ContainingType
            : model.GetSymbolInfo(expression).Symbol as INamedTypeSymbol ?? model.GetTypeInfo(expression).Type ?? method.ContainingType;
        return new Site { Method = method, Arguments = call.ArgumentList, Receiver = receiver, ReceiverExpression = expression };
    }

    static IEnumerable<(SyntaxNode At, Site Site)> Selected(Repository repository, SemanticModel model, Selection selection, SyntaxNode node, Site? site)
    {
        switch (selection.Form)
        {
            case "call" when node is InvocationExpressionSyntax && site is not null:
                if ((selection.Receiver.Length == 0 || Symbols.IsOrDerivesFrom(site.Receiver, selection.Receiver))
                    && !Symbols.IsOrDerivesFrom(site.Receiver, selection.ReceiverNot)
                    && (selection.Method.Length == 0 || selection.Method.Contains(site.Method!.Name)))
                    yield return (node, site);
                break;
            case "creation" when node is BaseObjectCreationExpressionSyntax && site is not null:
                if (Symbols.IsOrDerivesFrom(site.CreatedType, selection.Type)) yield return (node, site);
                break;
            case "argument" when site is { Arguments: { } list }:
                if (selection.CalleeOutsideRepository && IsOfRepository(repository, site.Method!)) break;
                foreach (var argument in list.Arguments)
                    if (Symbols.IsOrDerivesFrom(model.GetTypeInfo(argument.Expression).Type, selection.Type))
                        yield return (argument, site);
                break;
            case "declaration" when node is TypeDeclarationSyntax type && model.GetDeclaredSymbol(type) is { } declared:
                if (declared.AllInterfaces.Any(face => selection.Implements.Contains(Symbols.FullName(face))))
                    yield return (type, new Site { Declared = declared });
                break;
            case "statements" when node is MethodDeclarationSyntax method && method.Identifier.Text == selection.InMethod:
                var statements = method.Body?.Statements.Select(statement => (Node: (SyntaxNode)statement, Expression: (statement as ExpressionStatementSyntax)?.Expression)).ToList()
                    ?? (method.ExpressionBody is { } body ? [(body.Expression, body.Expression)] : []);
                foreach (var (statement, expression) in statements)
                    yield return (statement, expression is InvocationExpressionSyntax call && Symbols.Called(model, call) is { } called ? CallSite(model, call, called) : new Site());
                break;
            case "members" when node is TypeDeclarationSyntax type && type.Identifier.Text == selection.TypeNamed && !Symbols.IsTopLevelType(type):
                foreach (var property in type.Members.OfType<PropertyDeclarationSyntax>())
                    yield return (property, new Site { Member = property.Identifier.Text, MemberType = TypeText(model, property.Type) });
                if (type is RecordDeclarationSyntax { ParameterList: { } parameters })
                    foreach (var parameter in parameters.Parameters)
                        yield return (parameter, new Site { Member = parameter.Identifier.Text, MemberType = parameter.Type is null ? null : TypeText(model, parameter.Type) });
                break;
        }
    }

    static bool IsOfRepository(Repository repository, IMethodSymbol method) =>
        (method.ReducedFrom ?? method).OriginalDefinition.DeclaringSyntaxReferences.Any(reference => repository.Relative(reference.SyntaxTree.FilePath) is not null);

    static string TypeText(SemanticModel model, TypeSyntax syntax) =>
        model.GetTypeInfo(syntax).Type?.ToDisplayString(SymbolDisplayFormat.MinimallyQualifiedFormat) ?? syntax.ToString();

    static Dictionary<string, string> Columns(FactSpec spec, Site site, SemanticModel model)
    {
        var values = new Dictionary<string, string>(StringComparer.Ordinal);
        void Set(string name, string? value)
        {
            if (value is not null) values[name] = value;
        }

        foreach (var column in spec.Columns.Where(column => column.CallOn is null && column.DeclaredAt is null))
            Set(column.Name, column.Source is { } source ? Value(source, site, model) : column.FirstOf.Select(each => Value(each, site, model)).FirstOrDefault(value => value is not null));
        foreach (var column in spec.Columns.Where(column => column.CallOn is not null))
            Set(column.Name, site.ReceiverExpression is IdentifierNameSyntax or MemberAccessExpressionSyntax
                && Symbols.IsOrDerivesFrom(site.Receiver, [column.CallOn!]) && column.Reads.All(values.ContainsKey) ? "true" : "false");
        return values;
    }

    static string? Value(string source, Site site, SemanticModel model)
    {
        var (form, at) = source.Split(':', 2) is [var head, var tail] ? (head, tail) : (source, "");
        var argument = int.TryParse(at, out var position) && site.Arguments is { } list && position < list.Arguments.Count
            ? list.Arguments[position].Expression
            : null;
        switch (form)
        {
            case "callee_name": return site.Method?.Name;
            case "callee":
                if (site.CreatedType is not null) return "new " + Symbols.FullName(site.CreatedType);
                return site.Method is { } method ? Symbols.FullName((method.ReducedFrom ?? method).ContainingType) + "." + method.Name : null;
            case "argument_form": return site.Method is null ? null : ArgumentForm(argument, model);
            case "argument_text": return ArgumentText(argument, model);
            case "type_argument":
                if (site.Method is not { TypeArguments.Length: > 0 } generic) return null;
                var arguments = generic.TypeArguments;
                var index = at switch { "first" => 0, "last" => arguments.Length - 1, _ => position };
                return index < arguments.Length ? Symbols.FullNameOrNull(arguments[index]) : null;
            case "only_argument_type":
                return site.Arguments is { Arguments: [var only] } ? Symbols.FullNameOrNull(model.GetTypeInfo(only.Expression).Type) : null;
            case "member_name": return site.Member;
            case "member_type": return site.MemberType;
            case "type_name": return site.Declared?.Name;
            case "container_kind":
                return site.Declared?.ContainingType is { } container ? container.TypeKind.ToString().ToLowerInvariant() : null;
            case "container_static":
                return site.Declared is { } declared ? declared.ContainingType is { IsStatic: true } ? "true" : "false" : null;
            default: return null;
        }
    }

    static ExpressionSyntax? Written(ExpressionSyntax? expression, SemanticModel model)
    {
        while (true)
            switch (expression)
            {
                case ParenthesizedExpressionSyntax parenthesized: expression = parenthesized.Expression; break;
                case BaseObjectCreationExpressionSyntax { ArgumentList.Arguments: [var first, ..] } creation when model.GetTypeInfo(creation).Type?.Name == "Uri":
                    expression = first.Expression;
                    break;
                default: return expression;
            }
    }

    static string ArgumentForm(ExpressionSyntax? expression, SemanticModel model) => Written(expression, model) switch
    {
        null => "none",
        LiteralExpressionSyntax literal when literal.IsKind(SyntaxKind.StringLiteralExpression) => "literal",
        InterpolatedStringExpressionSyntax => "interpolated",
        var other => model.GetConstantValue(other).Value is string ? "constant" : "none",
    };

    static string? ArgumentText(ExpressionSyntax? expression, SemanticModel model) => Written(expression, model) switch
    {
        null => null,
        InterpolatedStringExpressionSyntax interpolated =>
            string.Concat(interpolated.Contents.Select(part => part is InterpolatedStringTextSyntax text ? text.TextToken.ValueText : "{}")),
        var other => model.GetConstantValue(other).Value as string,
    };
}

sealed record Row(Unit? Unit, string File, int Line, SortedDictionary<string, string> Columns);

/// <summary>The rows of the `[[fact]]` entries of the profile.</summary>
sealed class DeclaredFacts(Units units, List<FileRecord> files)
{
    public Dictionary<string, List<Row>> Read(List<FactSpec> specs, List<FileRecord> area)
    {
        var declaringFiles = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (var file in files)
            foreach (var shape in file.Shapes.Where(shape => shape.Declared))
                declaringFiles.TryAdd(shape.FullName, file.Path);

        var rows = new Dictionary<string, List<Row>>();
        foreach (var spec in specs) rows[spec.Name] = [];
        foreach (var file in area)
            foreach (var site in file.Facts)
            {
                var unit = units.Holding(file.Path, site.Holder);
                if (site.InRole is { } role && unit?.Kind.Role != role) continue;
                if (site.NestedInKind is { } kind && unit?.Kind.Name != kind) continue;
                var columns = new SortedDictionary<string, string>(site.Columns, StringComparer.Ordinal);
                foreach (var column in specs.First(spec => spec.Name == site.Fact).Columns.Where(column => column.DeclaredAt is not null))
                    if (columns.TryGetValue(column.DeclaredAt!, out var type))
                        columns[column.Name] = declaringFiles.GetValueOrDefault(type) ?? "outside";
                var row = new Row(unit, file.Path, site.Line, columns);
                if (!rows[site.Fact].Any(known => known.File == row.File && known.Line == row.Line && known.Columns.SequenceEqual(row.Columns)))
                    rows[site.Fact].Add(row);
            }

        return rows;
    }
}
