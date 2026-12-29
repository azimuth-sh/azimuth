using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

/// <summary>Where each member is declared, for the steps that read what a member's own code names.</summary>
static class DeclarationReading
{
    public static Declaration[] Read(SemanticModel model, SyntaxNode root)
    {
        var found = new List<Declaration>();
        void Add(SyntaxNode node, ISymbol? symbol)
        {
            if (symbol is not null && Symbols.Id(symbol) is { } id) found.Add(new Declaration(id, node.SpanStart, node.Span.Length));
        }

        foreach (var node in root.DescendantNodes())
            switch (node)
            {
                case BaseMethodDeclarationSyntax or PropertyDeclarationSyntax or IndexerDeclarationSyntax or EventDeclarationSyntax or VariableDeclaratorSyntax:
                    Add(node, model.GetDeclaredSymbol(node));
                    break;
                // A positional record declares a property with each parameter.
                case ParameterSyntax { Parent.Parent: RecordDeclarationSyntax record } parameter:
                    Add(node, (model.GetDeclaredSymbol(record) as INamedTypeSymbol)?.GetMembers(parameter.Identifier.Text).FirstOrDefault());
                    break;
                // The declaration of a primary constructor is its type.
                case TypeDeclarationSyntax { ParameterList: not null } type when model.GetDeclaredSymbol(type) is INamedTypeSymbol symbol:
                    foreach (var constructor in symbol.InstanceConstructors.Where(each => each.DeclaringSyntaxReferences.Any(reference => reference.Span == type.Span)))
                        Add(node, constructor);
                    break;
            }

        return found.ToArray();
    }
}
