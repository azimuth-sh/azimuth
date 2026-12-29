using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

static class SignatureReading
{
    public static Signature[] Read(CompilationUnitSyntax root)
    {
        var found = new List<Signature>();
        foreach (var directive in root.Usings.Where(directive => directive.GlobalKeyword.IsKind(SyntaxKind.GlobalKeyword)))
            found.Add(new Signature("global-using", "", Text(directive, _ => true)));
        foreach (var attributes in root.AttributeLists)
            found.Add(new Signature("assembly-attribute", "", Text(attributes, _ => true)));
        foreach (var member in root.DescendantNodes().OfType<MemberDeclarationSyntax>())
        {
            var (kind, name) = member switch
            {
                BaseTypeDeclarationSyntax type => ("type", type.Identifier.Text),
                DelegateDeclarationSyntax type => ("type", type.Identifier.Text),
                MethodDeclarationSyntax method => ("member", method.Identifier.Text),
                ConstructorDeclarationSyntax constructor => ("member", constructor.Identifier.Text),
                PropertyDeclarationSyntax property => ("member", property.Identifier.Text),
                EventDeclarationSyntax happened => ("member", happened.Identifier.Text),
                EnumMemberDeclarationSyntax value => ("member", value.Identifier.Text),
                BaseFieldDeclarationSyntax field => ("member", string.Join(' ', field.Declaration.Variables.Select(variable => variable.Identifier.Text))),
                IndexerDeclarationSyntax => ("indexer", ""),
                OperatorDeclarationSyntax => ("operator", ""),
                ConversionOperatorDeclarationSyntax => ("conversion", ""),
                _ => (null, ""),
            };
            if (kind is null) continue;
            var constant = member is EnumMemberDeclarationSyntax || member is BaseFieldDeclarationSyntax { Modifiers: var modifiers } && modifiers.Any(SyntaxKind.ConstKeyword);
            var text = Text(member, node => node == member || node switch
            {
                BlockSyntax or ArrowExpressionClauseSyntax or MemberDeclarationSyntax => false,
                // The default of a parameter and the value of a constant are copied into the code that uses them.
                EqualsValueClauseSyntax value => constant || value.Parent is ParameterSyntax,
                _ => true,
            });
            var holders = member.Ancestors().Select(each => each switch
            {
                BaseNamespaceDeclarationSyntax space => space.Name.ToString(),
                BaseTypeDeclarationSyntax type => type.Identifier.Text,
                _ => "",
            }).Reverse();
            found.Add(new Signature(kind, name, string.Join('.', holders) + " " + text));
        }

        return found.ToArray();
    }

    static string Text(SyntaxNode node, Func<SyntaxNode, bool> read) => string.Join(' ', node.DescendantTokens(read).Select(token => token.Text));
}
