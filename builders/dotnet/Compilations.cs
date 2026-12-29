using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.Text;

namespace Azimuth.Graph.DotNet;

/// <summary>The compilations of a warm pass, made from the cached compile inputs when a file of one is bound.</summary>
sealed class Compilations(ProjectInput[] projects)
{
    readonly CSharpCompilation?[] built = new CSharpCompilation?[projects.Length];
    readonly Dictionary<string, MetadataReference> assemblies = new(StringComparer.Ordinal);

    public CSharpCompilation Of(int index)
    {
        if (built[index] is { } known) return known;
        var project = projects[index];
        var parse = new CSharpParseOptions(
                Enum.Parse<LanguageVersion>(project.Parse.Language), Enum.Parse<DocumentationMode>(project.Parse.Documentation),
                Enum.Parse<SourceCodeKind>(project.Parse.Kind), project.Parse.Symbols)
            .WithFeatures(project.Parse.Features);
        var trees = project.Documents
            .Select(path => CSharpSyntaxTree.ParseText(SourceText.From(new MemoryStream(File.ReadAllBytes(path))), parse, path))
            .Concat(project.Generated.Select(file => CSharpSyntaxTree.ParseText(file.Text, parse, file.Path)));
        var references = project.References.Select(Assembly)
            .Concat(project.ProjectReferences.Select(reference => Of(reference.Project).ToMetadataReference([.. reference.Aliases], reference.EmbedInteropTypes)));
        var options = project.Options;
        var configs = AnalyzerConfigSet.Create(
            project.AnalyzerConfigs.Select(path => AnalyzerConfig.Parse(SourceText.From(File.ReadAllText(path)), path)).ToList(), out _);
        return built[index] = CSharpCompilation.Create(project.AssemblyName, trees, references.ToList(),
            new CSharpCompilationOptions(Enum.Parse<OutputKind>(options.OutputKind))
                .WithMainTypeName(options.MainTypeName)
                .WithNullableContextOptions(Enum.Parse<NullableContextOptions>(options.Nullable))
                .WithAllowUnsafe(options.AllowUnsafe)
                .WithOverflowChecks(options.CheckOverflow)
                .WithGeneralDiagnosticOption(Enum.Parse<ReportDiagnostic>(options.GeneralDiagnostic))
                .WithWarningLevel(options.WarningLevel)
                .WithSpecificDiagnosticOptions(options.Diagnostics.ToDictionary(pair => pair.Key, pair => Enum.Parse<ReportDiagnostic>(pair.Value)))
                .WithUsings(options.Usings)
                .WithSyntaxTreeOptionsProvider(new ConfiguredSeverities(configs)));
    }

    MetadataReference Assembly(ReferenceInput reference)
    {
        var key = $"{reference.Path}|{string.Join(',', reference.Aliases)}|{reference.EmbedInteropTypes}";
        if (!assemblies.TryGetValue(key, out var known))
            assemblies[key] = known = MetadataReference.CreateFromFile(
                reference.Path, new MetadataReferenceProperties(MetadataImageKind.Assembly, [.. reference.Aliases], reference.EmbedInteropTypes));
        return known;
    }
}

/// <summary>The severities that the analyzer config files set, as the compiler reads them in a cold pass.</summary>
sealed class ConfiguredSeverities(AnalyzerConfigSet configs) : SyntaxTreeOptionsProvider
{
    public override GeneratedKind IsGenerated(SyntaxTree tree, CancellationToken cancellationToken) =>
        configs.GetOptionsForSourcePath(tree.FilePath).AnalyzerOptions.TryGetValue("generated_code", out var written) && bool.TryParse(written, out var generated)
            ? generated ? GeneratedKind.MarkedGenerated : GeneratedKind.NotGenerated
            : GeneratedKind.Unknown;

    public override bool TryGetDiagnosticValue(SyntaxTree tree, string diagnosticId, CancellationToken cancellationToken, out ReportDiagnostic severity) =>
        configs.GetOptionsForSourcePath(tree.FilePath).TreeOptions.TryGetValue(diagnosticId, out severity);

    public override bool TryGetGlobalDiagnosticValue(string diagnosticId, CancellationToken cancellationToken, out ReportDiagnostic severity) =>
        configs.GlobalConfigOptions.TreeOptions.TryGetValue(diagnosticId, out severity);
}
