using System.Runtime.CompilerServices;
using Microsoft.Build.Construction;
using Microsoft.Build.Evaluation;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.MSBuild;

namespace Azimuth.Graph.DotNet;

sealed record PackageUse(string Project, string Package, string File);

sealed record Loaded(List<CodeFile> Files, List<PackageUse> Packages);

/// <summary>A source file of the repository with what the compiler knows about it.</summary>
sealed record CodeFile(string Path, SyntaxTree Tree, SemanticModel Model, bool InArea);

static class Projects
{
    sealed record Evaluated(string Path, List<string> Compile, List<string> References, string AssetsFile, List<string> Packages);

    // Apart from the callers, so that no MSBuild type is loaded before the locator has registered one.
    [MethodImpl(MethodImplOptions.NoInlining)]
    static (Dictionary<string, Evaluated> Compiled, List<PackageUse> Packages) Evaluate(Repository repository, string solution)
    {
        var path = Path.GetFullPath(solution, repository.Root);
        if (!File.Exists(path)) throw new BuilderFailure($"the solution `{solution}` does not exist");
        using var collection = new ProjectCollection();
        var evaluated = new Dictionary<string, Evaluated>(StringComparer.Ordinal);

        Evaluated Read(string project)
        {
            if (evaluated.TryGetValue(project, out var known)) return known;
            var loaded = collection.LoadProject(project);
            var folder = Path.GetDirectoryName(project)!;
            string Full(string include) => Path.GetFullPath(include.Replace('\\', '/'), folder);
            return evaluated[project] = new Evaluated(project,
                loaded.GetItems("Compile").Select(item => Full(item.EvaluatedInclude)).ToList(),
                loaded.GetItems("ProjectReference").Select(item => Full(item.EvaluatedInclude)).ToList(),
                loaded.GetPropertyValue("ProjectAssetsFile"),
                loaded.GetItems("PackageReference").Where(item => item.GetMetadataValue("IsImplicitlyDefined") != "true")
                    .Select(item => item.EvaluatedInclude).Distinct(StringComparer.Ordinal).ToList());
        }

        var listed = SolutionFile.Parse(path).ProjectsInOrder
            .Where(project => project.ProjectType != SolutionProjectType.SolutionFolder && project.RelativePath.EndsWith(".csproj", StringComparison.OrdinalIgnoreCase))
            .Select(project => Path.GetFullPath(project.AbsolutePath.Replace('\\', '/')))
            .ToList();
        var packages = new List<PackageUse>();
        var queue = new Queue<string>();
        foreach (var project in listed)
        {
            var read = Read(project);
            if (repository.Relative(project) is { } relative && repository.InArea(relative))
                packages.AddRange(read.Packages.Select(package => new PackageUse(Path.GetFileNameWithoutExtension(project), package, relative)));
            if (read.Compile.Any(file => repository.Relative(file) is { } source && repository.InArea(source))) queue.Enqueue(project);
        }

        var compiled = new Dictionary<string, Evaluated>(StringComparer.Ordinal);
        while (queue.TryDequeue(out var project))
        {
            if (compiled.ContainsKey(project)) continue;
            compiled[project] = Read(project);
            foreach (var reference in compiled[project].References) queue.Enqueue(reference);
        }

        foreach (var project in compiled.Values)
            if (project.AssetsFile != "" && !File.Exists(project.AssetsFile))
                throw new BuilderFailure($"the project `{Path.GetRelativePath(repository.Root, project.Path)}` is not restored. Run `dotnet restore {solution}`");
        return (compiled, packages);
    }

    public static async Task<Loaded> Load(Repository repository, string solution)
    {
        var (compiled, packages) = Evaluate(repository, solution);
        using var workspace = MSBuildWorkspace.Create();
        using var failures = workspace.RegisterWorkspaceFailedHandler(failed => Console.Error.WriteLine(failed.Diagnostic.Message));
        foreach (var project in compiled.Keys.Order(StringComparer.Ordinal))
            if (!workspace.CurrentSolution.Projects.Any(loaded => loaded.FilePath == project))
                await workspace.OpenProjectAsync(project);

        var files = new SortedDictionary<string, CodeFile>(StringComparer.Ordinal);
        foreach (var project in workspace.CurrentSolution.Projects.Where(project => project.FilePath is { } path && compiled.ContainsKey(path))
                     .OrderBy(project => project.FilePath, StringComparer.Ordinal).ThenBy(project => project.Name, StringComparer.Ordinal))
        {
            var compilation = await project.GetCompilationAsync() ?? throw new BuilderFailure($"the project `{project.Name}` has no compilation");
            foreach (var document in project.Documents.Where(document => document.FilePath?.EndsWith(".cs", StringComparison.OrdinalIgnoreCase) == true))
            {
                if (repository.Relative(document.FilePath) is not { } relative || files.ContainsKey(relative)) continue;
                var tree = await document.GetSyntaxTreeAsync() ?? throw new BuilderFailure($"`{relative}` has no syntax tree");
                files[relative] = new CodeFile(relative, tree, compilation.GetSemanticModel(tree), repository.InArea(relative));
            }
        }

        return new Loaded(files.Values.ToList(), packages);
    }
}
