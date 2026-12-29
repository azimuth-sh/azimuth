using System.Globalization;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

/// <summary>Binds one file and records what every later step reads of it.</summary>
static class Extraction
{
    // A source generator writes code for these, and a warm pass reuses the code of the cold pass.
    static readonly string[] GeneratorAttributes = ["GeneratedRegex", "LoggerMessage", "JsonSerializable"];

    public static FileRecord Read(Repository repository, Profile profile, SemanticModel model, SyntaxTree tree, string path, string digest)
    {
        var root = (CompilationUnitSyntax)tree.GetRoot();
        var topLevelStatements = root.ChildNodes().OfType<GlobalStatementSyntax>().Any();
        var lines = tree.GetText().Lines;
        var references = References.Read(repository, model, root);
        var routes = RouteReading.Read(repository, model, root);
        var bases = BaseReading.Read(repository, model, root);
        var types = TypeReading.Top(repository, model, root);
        return new FileRecord
        {
            Path = path,
            Digest = digest,
            Error = repository.InArea(path) ? FirstError(model) : null,
            Loose = !Symbols.TopLevelTypes(root).Any() || topLevelStatements,
            TopLevelStatements = topLevelStatements,
            Generating = GeneratorAttributes.Any(tree.GetText().ToString().Contains),
            // A text that ends with a line break has one more, empty line after its last one.
            Lines = lines[^1].Span.IsEmpty ? Math.Max(1, lines.Count - 1) : lines.Count,
            Types = types,
            Shapes = TypeReading.Shapes(model, root),
            References = references,
            Declarations = DeclarationReading.Read(model, root),
            Invocations = StartUpReading.Invocations(model, root),
            MainMethods = StartUpReading.MainMethods(model, root),
            Bases = bases,
            Routes = routes.Calls,
            Groups = routes.Groups,
            Prefixes = routes.Prefixes,
            Tests = TestReading.Read(model, root),
            Calls = NeedReading.Read(repository, profile, model, root),
            Facts = FactReading.Read(repository, profile.Facts, model, root),
            Resources = FactReading.Read(repository, profile.ResourceSelections, model, root),
            Signatures = SignatureReading.Read(root),
            Mentions = Mentions(model, root),
            Referenced = references.Where(reference => reference.To is not null).Select(reference => reference.To!.File)
                .Concat(types.SelectMany(type => type.Interfaces).Select(face => face.Argument?.Place?.File).OfType<string>())
                .Concat(bases.Select(face => face.Place?.File).OfType<string>())
                .Concat(routes.Calls.Select(call => call.HandlerFile).OfType<string>())
                .Where(file => file != path && !repository.InArea(file))
                .Distinct(StringComparer.Ordinal)
                .ToDictionary(file => file, file => "", StringComparer.Ordinal),
        };
    }

    static string? FirstError(SemanticModel model)
    {
        var error = model.GetDiagnostics().Where(diagnostic => diagnostic.Severity == DiagnosticSeverity.Error)
            .OrderBy(diagnostic => diagnostic.Location.SourceSpan.Start).FirstOrDefault();
        if (error is null) return null;
        var line = error.Location.GetLineSpan().StartLinePosition.Line + 1;
        return $"error {error.Id} at line {line}: {error.GetMessage(CultureInfo.InvariantCulture)}";
    }

    /// <summary>Each name the file writes, and the names of the types it uses without writing them.</summary>
    static string[] Mentions(SemanticModel model, SyntaxNode root)
    {
        var names = new SortedSet<string>(StringComparer.Ordinal);
        foreach (var node in root.DescendantNodes())
        {
            if (node is SimpleNameSyntax simple) names.Add(simple.Identifier.ValueText);
            var symbol = node switch
            {
                SimpleNameSyntax => model.GetSymbolInfo(node).Symbol,
                BaseObjectCreationExpressionSyntax => model.GetTypeInfo(node).Type,
                _ => null,
            };
            if (symbol is null) continue;
            names.Add(symbol.Name);
            if (symbol.ContainingType is { } type) names.Add(type.Name);
        }

        return names.ToArray();
    }
}
