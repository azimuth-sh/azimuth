using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

/// <summary>A setting that code reads, by the position of the `[[resource]]` entry that picks the read out.</summary>
sealed record SettingRead(int Entry, string Name);

/// <summary>What the code that sets a base says of it: the settings it reads and the host it writes.</summary>
sealed record BaseValue(SettingRead[] Settings, string? Host);

/// <summary>The base that a client was given.</summary>
sealed record ClientBase(string? Name, BaseValue? Value);

/// <summary>Reads, in one file, the code that sets the base of a call.</summary>
sealed class BaseValues(Repository repository, Profile profile, SemanticModel model)
{
    readonly List<FactSpec> settings = profile.ResourceSelections
        .Where(spec => profile.Resources[int.Parse(spec.Name)] is { Kind: "setting", Edge: "uses" }).ToList();

    public BaseValue? Of(ExpressionSyntax expression) => Read([expression]);

    public BaseValue? Of(ISymbol symbol) => Read(Setters(symbol));

    /// <summary>The base of the client that receives a call, where one place of the file gives it.</summary>
    public ClientBase? Client(ExpressionSyntax? receiver)
    {
        if (receiver is null || model.GetSymbolInfo(receiver).Symbol is not { } client || client is not (ILocalSymbol or IFieldSymbol or IPropertySymbol or IParameterSymbol))
            return null;
        var given = Setters(client).OfType<BaseObjectCreationExpressionSyntax>()
            .SelectMany(creation => creation.Initializer?.Expressions.OfType<AssignmentExpressionSyntax>() ?? [])
            .Where(assignment => assignment.Left is IdentifierNameSyntax { Identifier.ValueText: "BaseAddress" })
            .Concat(receiver.SyntaxTree.GetRoot().DescendantNodes().OfType<AssignmentExpressionSyntax>()
                .Where(assignment => assignment.Left is MemberAccessExpressionSyntax { Name.Identifier.ValueText: "BaseAddress" } access
                    && SymbolEqualityComparer.Default.Equals(model.GetSymbolInfo(access.Expression).Symbol, client)))
            .Select(assignment => assignment.Right).ToList();
        if (given is not [var written]) return null;

        var named = written;
        while (named is BaseObjectCreationExpressionSyntax { ArgumentList.Arguments: [var first, ..] }) named = first.Expression;
        while (named is PostfixUnaryExpressionSyntax suppressed) named = suppressed.Operand;
        var name = named is IdentifierNameSyntax or MemberAccessExpressionSyntax ? model.GetSymbolInfo(named).Symbol?.Name : null;
        return new ClientBase(name, Of(written));
    }

    /// <summary>The expressions that give a local, field or property its value.</summary>
    IEnumerable<ExpressionSyntax> Setters(ISymbol symbol)
    {
        var tree = model.SyntaxTree;
        if (symbol is not (ILocalSymbol or IFieldSymbol or IPropertySymbol)) return [];
        var declared = symbol.DeclaringSyntaxReferences.Where(reference => reference.SyntaxTree == tree).Select(reference => reference.GetSyntax()).ToList();
        var written = declared.Select(node => node switch
        {
            VariableDeclaratorSyntax variable => variable.Initializer?.Value,
            PropertyDeclarationSyntax property => property.Initializer?.Value ?? property.ExpressionBody?.Expression
                ?? property.AccessorList?.Accessors.FirstOrDefault(accessor => accessor.Keyword.IsKind(SyntaxKind.GetKeyword))?.ExpressionBody?.Expression,
            _ => null,
        }).OfType<ExpressionSyntax>();
        return written.Concat(tree.GetRoot().DescendantNodes().OfType<AssignmentExpressionSyntax>()
            .Where(assignment => assignment.Parent is not InitializerExpressionSyntax
                && SymbolEqualityComparer.Default.Equals(model.GetSymbolInfo(assignment.Left).Symbol, symbol))
            .Select(assignment => assignment.Right)).ToList();
    }

    BaseValue? Read(IEnumerable<ExpressionSyntax> expressions)
    {
        var reads = new List<SettingRead>();
        string? host = null;
        var visited = new HashSet<ISymbol>(SymbolEqualityComparer.Default);
        var queue = new Queue<ExpressionSyntax>(expressions);
        while (queue.TryDequeue(out var expression))
        {
            reads.AddRange(FactReading.Read(repository, settings, model, expression)
                .Where(site => site.Columns.ContainsKey("name"))
                .Select(site => new SettingRead(int.Parse(site.Fact), site.Columns["name"])));
            foreach (var node in expression.DescendantNodesAndSelf())
                if (node is LiteralExpressionSyntax { Token.Value: string text } && text.IndexOf("://", StringComparison.Ordinal) is var scheme and >= 0)
                    host ??= text[(scheme + 3)..].Split('/')[0];
                else if (node is IdentifierNameSyntax && model.GetSymbolInfo(node).Symbol is ILocalSymbol or IFieldSymbol or IPropertySymbol
                    && model.GetSymbolInfo(node).Symbol is { } named && visited.Add(named))
                    foreach (var setter in Setters(named)) queue.Enqueue(setter);
        }

        return reads.Count == 0 && host is null ? null : new BaseValue(reads.Distinct().ToArray(), host);
    }
}
