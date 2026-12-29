using System.Runtime.CompilerServices;
using System.Text.RegularExpressions;
using Microsoft.Build.Construction;
using Microsoft.Build.Evaluation;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.MSBuild;

namespace Azimuth.Graph.DotNet;

sealed record PackageUse(string Project, string Package, string File);

sealed record ReferenceInput(string Path, string[] Aliases, bool EmbedInteropTypes);

sealed record ProjectReferenceInput(int Project, string[] Aliases, bool EmbedInteropTypes);

sealed record ParseInput(string Language, string Documentation, string Kind, string[] Symbols, Dictionary<string, string> Features);

sealed record OptionsInput(
    string OutputKind, string? MainTypeName, string Nullable, bool AllowUnsafe, bool CheckOverflow, string GeneralDiagnostic, int WarningLevel,
    Dictionary<string, string> Diagnostics, string[] Usings);

/// <summary>A file that a source generator wrote in the cold pass.</summary>
sealed record GeneratedInput(string Path, string Text);

/// <summary>
/// What the compiler is given for one project. `Outside` is the folders outside the project's folder that a glob of its `Compile` items reaches,
/// and `Scan` is the `.cs` files below the project's folder and those.
/// </summary>
sealed record ProjectInput(
    string Name, string FilePath, string AssemblyName, string[] Documents, string[] Scan, ReferenceInput[] References,
    ProjectReferenceInput[] ProjectReferences, ParseInput Parse, OptionsInput Options, GeneratedInput[] Generated, string[] AnalyzerConfigs, string[] Outside);

/// <summary>A project of the solution that holds no file of the area.</summary>
sealed record OtherProject(string FilePath, string[] Outside, string[] Scan);

/// <summary>
/// The compile inputs from MSBuild. `Written` holds the digests of the files that a build wrote, and `Configs` those of the analyzer config files.
/// </summary>
sealed record CompileInputs(
    ProjectInput[] Projects, OtherProject[] Others, PackageUse[] Packages, Dictionary<string, string> Written, Dictionary<string, string> Configs,
    Wiring Wiring);

/// <summary>A compile input read from the projects, with the compilation that MSBuild's workspace made of each.</summary>
sealed record Loaded(CompileInputs Inputs, List<Compilation> Compilations);

static class Projects
{
    sealed record Evaluated(
        string Path, List<string> Compile, List<string> References, string AssetsFile, List<string> Packages, string[] Outside, AppHostProject? AppHost);

    static Evaluated Read(ProjectCollection collection, string project)
    {
        var loaded = collection.LoadProject(project);
        var folder = Path.GetDirectoryName(project)!;
        string Full(string include) => Path.GetFullPath(include.Replace('\\', '/'), folder);
        var compile = loaded.GetItems("Compile").Select(item => Full(item.EvaluatedInclude)).ToList();
        var references = loaded.GetItems("ProjectReference").ToList();
        var evaluated = new Evaluated(project,
            compile,
            references.Select(item => Full(item.EvaluatedInclude)).ToList(),
            loaded.GetPropertyValue("ProjectAssetsFile"),
            loaded.GetItems("PackageReference").Where(item => item.GetMetadataValue("IsImplicitlyDefined") != "true")
                .Select(item => item.EvaluatedInclude).Distinct(StringComparer.Ordinal).ToList(),
            loaded.GetAllGlobs("Compile").SelectMany(glob => glob.IncludeGlobs)
                .Select(glob => glob.Replace('\\', '/'))
                .Where(glob => glob.IndexOfAny(['*', '?']) >= 0)
                // The folder that the glob names before its first wildcard.
                .Select(glob => Full(glob[..(glob.LastIndexOf('/', glob.IndexOfAny(['*', '?'])) + 1)] is { Length: > 0 } start ? start : "."))
                .Select(Path.TrimEndingDirectorySeparator)
                .Where(start => start != folder && !start.StartsWith(folder + Path.DirectorySeparatorChar, StringComparison.Ordinal))
                .Distinct(StringComparer.Ordinal).Order(StringComparer.Ordinal).ToArray(),
            null);
        if (!string.Equals(loaded.GetPropertyValue("IsAspireHost"), "true", StringComparison.OrdinalIgnoreCase)) return evaluated;

        var types = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (var item in references)
        {
            var path = Full(item.EvaluatedInclude);
            // The name that the Aspire SDK gives the type of a referenced project.
            var type = item.GetMetadataValue("AspireProjectMetadataTypeName") is { Length: > 0 } written ? written
                : Regex.Replace(Path.GetFileNameWithoutExtension(path), @"\W", "_");
            types[type] = path;
        }

        return evaluated with { AppHost = new AppHostProject(project, compile, types, evaluated.Outside) };
    }

    /// <summary>The files that a project compiles, by its evaluation alone: no target runs.</summary>
    // Apart from the callers, so that no MSBuild type is loaded before the locator has registered one.
    [MethodImpl(MethodImplOptions.NoInlining)]
    public static HashSet<string> Compiled(string project)
    {
        Console.Error.WriteLine("MSBuild ran");
        using var collection = new ProjectCollection();
        return Read(collection, project).Compile.ToHashSet(StringComparer.Ordinal);
    }

    [MethodImpl(MethodImplOptions.NoInlining)]
    static (List<string> Compiled, List<string> Others, List<PackageUse> Packages, Dictionary<string, string[]> Outside, Wiring Wiring) Evaluate(
        Repository repository, string solution)
    {
        var path = Path.GetFullPath(solution, repository.Root);
        if (!File.Exists(path)) throw new BuilderFailure($"the solution `{solution}` does not exist");
        Console.Error.WriteLine("MSBuild ran");
        using var collection = new ProjectCollection();
        var evaluated = new Dictionary<string, Evaluated>(StringComparer.Ordinal);
        Evaluated Known(string project) => evaluated.TryGetValue(project, out var known) ? known : evaluated[project] = Read(collection, project);

        var listed = SolutionFile.Parse(path).ProjectsInOrder
            .Where(project => project.ProjectType != SolutionProjectType.SolutionFolder && project.RelativePath.EndsWith(".csproj", StringComparison.OrdinalIgnoreCase))
            .Select(project => Path.GetFullPath(project.AbsolutePath.Replace('\\', '/')))
            .ToList();
        var packages = new List<PackageUse>();
        var queue = new Queue<string>();
        foreach (var project in listed)
        {
            var read = Known(project);
            if (repository.Relative(project) is { } relative && repository.InArea(relative))
                packages.AddRange(read.Packages.Select(package => new PackageUse(Path.GetFileNameWithoutExtension(project), package, relative)));
            if (read.Compile.Any(file => repository.Relative(file) is { } source && repository.InArea(source))) queue.Enqueue(project);
        }

        var wiring = WiringReading.Read(
            repository, listed.Select(project => Known(project).AppHost).OfType<AppHostProject>().ToList(), project => Known(project).References);
        var compiled = new Dictionary<string, Evaluated>(StringComparer.Ordinal);
        while (queue.TryDequeue(out var project))
        {
            if (compiled.ContainsKey(project)) continue;
            compiled[project] = Known(project);
            foreach (var reference in compiled[project].References) queue.Enqueue(reference);
        }

        foreach (var project in compiled.Values)
            if (project.AssetsFile != "" && !File.Exists(project.AssetsFile))
                throw new BuilderFailure($"the project `{Path.GetRelativePath(repository.Root, project.Path)}` is not restored. Run `dotnet restore {solution}`");
        return (compiled.Keys.Order(StringComparer.Ordinal).ToList(), listed.Where(project => !compiled.ContainsKey(project)).ToList(), packages,
            evaluated.ToDictionary(pair => pair.Key, pair => pair.Value.Outside, StringComparer.Ordinal), wiring);
    }

    /// <summary>The `.cs` files below a project's folder and the other folders its globs reach, as the folders hold them now.</summary>
    public static string[] Scan(string project, string[] outside) =>
        outside.Prepend(Path.GetDirectoryName(project)!).SelectMany(folder => ScanFolder(folder)).Distinct(StringComparer.Ordinal).Order(StringComparer.Ordinal).ToArray();

    public static string[] ScanFolder(string root) => ScanFolder(root, "*.cs");

    public static string[] ScanFolder(string root, string pattern)
    {
        var found = new List<string>();
        void Walk(string folder)
        {
            found.AddRange(Directory.EnumerateFiles(folder, pattern));
            foreach (var child in Directory.EnumerateDirectories(folder))
                if (Path.GetFileName(child) is not ("bin" or "obj" or "node_modules" or ".git" or ".azimuth")) Walk(child);
        }

        if (Directory.Exists(root)) Walk(root);
        found.Sort(StringComparer.Ordinal);
        return found.ToArray();
    }

    /// <summary>
    /// The digests of the analyzer config files that the compiler was given, and of those that stand in a folder above a compiled file,
    /// so that a file that appears there is seen.
    /// </summary>
    public static Dictionary<string, string> Configs(ProjectInput[] projects)
    {
        var folders = new HashSet<string>(StringComparer.Ordinal);
        foreach (var document in projects.SelectMany(project => project.Documents))
            for (var folder = Path.GetDirectoryName(document); folder is not null && folders.Add(folder); folder = Path.GetDirectoryName(folder)) { }
        return folders.SelectMany(folder => new[] { Path.Combine(folder, ".editorconfig"), Path.Combine(folder, ".globalconfig") })
            .Concat(projects.SelectMany(project => project.AnalyzerConfigs))
            .Distinct(StringComparer.Ordinal).Where(File.Exists)
            .ToDictionary(file => file, Cache.DigestOfFile, StringComparer.Ordinal);
    }

    public static async Task<Loaded> Load(Repository repository, string solution)
    {
        var (compiled, others, packages, outside, wiring) = Evaluate(repository, solution);
        using var workspace = MSBuildWorkspace.Create();
        using var failures = workspace.RegisterWorkspaceFailedHandler(failed => Console.Error.WriteLine(failed.Diagnostic.Message));
        foreach (var project in compiled)
            if (!workspace.CurrentSolution.Projects.Any(loaded => loaded.FilePath == project))
                await workspace.OpenProjectAsync(project);

        var projects = workspace.CurrentSolution.Projects.Where(project => project.FilePath is { } path && compiled.Contains(path))
            .OrderBy(project => project.FilePath, StringComparer.Ordinal).ThenBy(project => project.Name, StringComparer.Ordinal).ToList();
        var inputs = new List<ProjectInput>();
        var compilations = new List<Compilation>();
        foreach (var project in projects)
        {
            compilations.Add(await project.GetCompilationAsync() ?? throw new BuilderFailure($"the project `{project.Name}` has no compilation"));
            var generated = new List<GeneratedInput>();
            foreach (var document in await project.GetSourceGeneratedDocumentsAsync())
                generated.Add(new GeneratedInput(document.FilePath ?? document.Name, (await document.GetTextAsync()).ToString()));
            inputs.Add(Capture(project, projects, generated.ToArray(), outside[project.FilePath!]));
        }

        var written = inputs.SelectMany(project => project.Documents).Distinct(StringComparer.Ordinal)
            .Where(document => repository.Relative(document) is null && IsChecked(document))
            .ToDictionary(document => document, Cache.DigestOfFile, StringComparer.Ordinal);
        return new Loaded(
            new CompileInputs(
                inputs.ToArray(), others.Select(project => new OtherProject(project, outside[project], Scan(project, outside[project]))).ToArray(),
                packages.ToArray(), written, Configs(inputs.ToArray()), wiring),
            compilations);
    }

    // A build rewrites the assembly attributes with each commit, and they change no fact.
    static bool IsChecked(string file) =>
        !file.EndsWith(".AssemblyInfo.cs", StringComparison.Ordinal) && !file.EndsWith(".AssemblyAttributes.cs", StringComparison.Ordinal);

    static ProjectInput Capture(Microsoft.CodeAnalysis.Project project, List<Microsoft.CodeAnalysis.Project> projects, GeneratedInput[] generated, string[] outside)
    {
        var compilation = (CSharpCompilationOptions)project.CompilationOptions!;
        var parse = (CSharpParseOptions)project.ParseOptions!;
        var references = project.MetadataReferences.OfType<PortableExecutableReference>()
            .Select(reference => new ReferenceInput(reference.FilePath!, reference.Properties.Aliases.ToArray(), reference.Properties.EmbedInteropTypes)).ToArray();
        var projectReferences = project.ProjectReferences
            .Select(reference => new ProjectReferenceInput(
                projects.FindIndex(each => each.Id == reference.ProjectId), reference.Aliases.ToArray(), reference.EmbedInteropTypes))
            .Where(reference => reference.Project >= 0).ToArray();
        return new ProjectInput(
            project.Name, project.FilePath!, project.AssemblyName,
            project.Documents.Select(document => document.FilePath).OfType<string>().Where(path => path.EndsWith(".cs", StringComparison.OrdinalIgnoreCase)).ToArray(),
            Scan(project.FilePath!, outside), references, projectReferences,
            new ParseInput(
                parse.SpecifiedLanguageVersion.ToString(), parse.DocumentationMode.ToString(), parse.Kind.ToString(), parse.PreprocessorSymbolNames.ToArray(),
                parse.Features.ToDictionary(pair => pair.Key, pair => pair.Value)),
            new OptionsInput(
                compilation.OutputKind.ToString(), compilation.MainTypeName, compilation.NullableContextOptions.ToString(), compilation.AllowUnsafe,
                compilation.CheckOverflow, compilation.GeneralDiagnosticOption.ToString(), compilation.WarningLevel,
                compilation.SpecificDiagnosticOptions.ToDictionary(pair => pair.Key, pair => pair.Value.ToString()), compilation.Usings.ToArray()),
            generated, project.AnalyzerConfigDocuments.Select(document => document.FilePath).OfType<string>().ToArray(), outside);
    }
}
