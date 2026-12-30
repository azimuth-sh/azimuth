using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

/// <summary>A setting or a resource name of a started project, with the component whose address it gets.</summary>
sealed record Fill(string Name, string? Component);

/// <summary>A project that an AppHost starts. `Compiles` is its project file and those it references.</summary>
sealed record StartedProject(string[] Compiles, Fill[] Settings, Fill[] Names);

/// <summary>The digests of the code that states the wiring.</summary>
sealed record AppHost(string Project, string[] Outside, Dictionary<string, string> Files);

/// <summary>A started project whose folder lies in a library area, with the place of its `AddProject`.</summary>
sealed record LibraryProject(string Project, string Folder, string File, int Line);

sealed record Wiring(AppHost[] AppHosts, StartedProject[] Started, LibraryProject[] Libraries);

/// <summary>An AppHost project as MSBuild evaluates it. `Projects` is each referenced project by the name of its type in `Projects`.</summary>
sealed record AppHostProject(string Path, List<string> Compile, Dictionary<string, string> Projects, string[] Outside);

/// <summary>
/// Reads the wiring from the syntax of the AppHost, because the types that name its projects exist only after a build of it.
/// </summary>
static class WiringReading
{
    sealed class Started(string name, string? project, string file, int line)
    {
        public string File { get; } = file;
        public int Line { get; } = line;
        public string Name { get; } = name;
        public string? Project { get; } = project;
        public List<(string Name, Started From)> Settings { get; } = [];
        public List<Started> Referenced { get; } = [];
    }

    public static Wiring Read(Repository repository, List<AppHostProject> appHosts, Func<string, List<string>> references)
    {
        var files = new List<AppHost>();
        var started = new List<StartedProject>();
        var libraries = new List<LibraryProject>();
        foreach (var appHost in appHosts)
        {
            var code = appHost.Compile.Where(File.Exists).ToList();
            files.Add(new AppHost(appHost.Path, appHost.Outside,
                code.Concat(Projects.Scan(appHost.Path, appHost.Outside)).Distinct(StringComparer.Ordinal)
                    .ToDictionary(file => file, Cache.DigestOfFile, StringComparer.Ordinal)));
            var resources = code.SelectMany(file => ReadFile(appHost, file)).ToList();
            string? ComponentOf(Started resource) => repository.Relative(resource.Project) is { } project ? repository.ComponentAt(project) : null;
            foreach (var resource in resources)
                if (resource.Project is { } project)
                {
                    // A library runs as no component, so nothing that the AppHost gives it is read.
                    if (repository.Relative(project) is { } path && repository.LiesInLibrary(path))
                        libraries.Add(new LibraryProject(
                            Path.GetFileNameWithoutExtension(project), path[..Math.Max(path.LastIndexOf('/'), 0)],
                            repository.Relative(resource.File) ?? resource.File, resource.Line));
                    else
                        started.Add(new StartedProject(
                            Closure(project, references),
                            resource.Settings.Select(fill => new Fill(fill.Name, ComponentOf(fill.From))).ToArray(),
                            resource.Referenced.Select(from => new Fill(from.Name, ComponentOf(from))).ToArray()));
                }
        }

        return new Wiring(files.ToArray(), started.ToArray(), libraries.ToArray());
    }

    static string[] Closure(string project, Func<string, List<string>> references)
    {
        var found = new HashSet<string>(StringComparer.Ordinal);
        var queue = new Queue<string>([project]);
        while (queue.TryDequeue(out var next))
            if (found.Add(next) && File.Exists(next))
                foreach (var reference in references(next)) queue.Enqueue(reference);
        return found.Order(StringComparer.Ordinal).ToArray();
    }

    static IEnumerable<Started> ReadFile(AppHostProject appHost, string file)
    {
        var root = CSharpSyntaxTree.ParseText(File.ReadAllText(file), path: file).GetRoot();
        var values = root.DescendantNodes()
            .Select(node => node switch
            {
                VariableDeclaratorSyntax { Initializer.Value: var value } declared => (Name: declared.Identifier.ValueText, Value: value),
                AssignmentExpressionSyntax { Left: IdentifierNameSyntax left, Right: var value } => (Name: left.Identifier.ValueText, Value: value),
                _ => (Name: "", Value: null!),
            })
            .Where(each => each.Value is not null)
            .ToLookup(each => each.Name, each => each.Value);
        var resources = new Dictionary<InvocationExpressionSyntax, Started>();
        var visited = new HashSet<string>(StringComparer.Ordinal);

        T? Named<T>(string name, Func<ExpressionSyntax, T?> read) where T : class
        {
            if (!visited.Add(name)) return null;
            var found = values[name].Select(read).OfType<T>().Distinct().ToList();
            visited.Remove(name);
            return found.Count == 1 ? found[0] : null;
        }

        string? Text(ExpressionSyntax expression) => expression switch
        {
            LiteralExpressionSyntax { Token.Value: string text } => text,
            IdentifierNameSyntax identifier => Named(identifier.Identifier.ValueText, Text),
            _ => null,
        };

        string? ProjectOf(InvocationExpressionSyntax call, SimpleNameSyntax method)
        {
            if (method is GenericNameSyntax { TypeArgumentList.Arguments: [var type] })
                return appHost.Projects.GetValueOrDefault(type.ToString().Split('.', ':')[^1]);
            if (call.ArgumentList.Arguments is not [_, var path, ..] || Text(path.Expression) is not { } written) return null;
            return Path.GetFullPath(written.Replace('\\', '/'), Path.GetDirectoryName(appHost.Path)!);
        }

        Started? Resource(ExpressionSyntax expression) => expression switch
        {
            IdentifierNameSyntax identifier => Named(identifier.Identifier.ValueText, Resource),
            InvocationExpressionSyntax { Expression: MemberAccessExpressionSyntax access } call =>
                access.Name.Identifier.ValueText != "AddProject" ? Resource(access.Expression)
                : resources.TryGetValue(call, out var known) ? known
                : call.ArgumentList.Arguments is [var first, ..] && Text(first.Expression) is { } name
                    ? resources[call] = new Started(name, ProjectOf(call, access.Name), file, access.Name.GetLocation().GetLineSpan().StartLinePosition.Line + 1)
                    : null,
            _ => null,
        };

        Started? Addressed(ExpressionSyntax expression) => expression switch
        {
            IdentifierNameSyntax identifier => Named(identifier.Identifier.ValueText, Addressed),
            InvocationExpressionSyntax { Expression: MemberAccessExpressionSyntax access } => access.Name.Identifier.ValueText switch
            {
                "GetEndpoint" => Resource(access.Expression),
                "Property" => Addressed(access.Expression),
                _ => null,
            },
            _ => null,
        };

        foreach (var call in root.DescendantNodes().OfType<InvocationExpressionSyntax>())
        {
            if (call.Expression is not MemberAccessExpressionSyntax access) continue;
            var arguments = call.ArgumentList.Arguments;
            switch (access.Name.Identifier.ValueText)
            {
                case "AddProject":
                    Resource(call);
                    break;
                case "WithEnvironment" when arguments is [var name, var value]:
                    if (Resource(access.Expression) is { } filled && Text(name.Expression) is { } setting && Addressed(value.Expression) is { } from)
                        filled.Settings.Add((setting, from));
                    break;
                case "WithReference" when arguments is [var referenced, ..]:
                    if (Resource(access.Expression) is { } referring && Resource(referenced.Expression) is { } other)
                        referring.Referenced.Add(other);
                    break;
            }
        }

        return resources.Values;
    }
}

/// <summary>The component that the wiring gives for the base of a call that stands in a file.</summary>
sealed class WiredBases
{
    readonly Profile profile;
    readonly ILookup<string, StartedProject> started;

    public WiredBases(Repository repository, Profile profile, CompileInputs compile)
    {
        this.profile = profile;
        started = compile.Projects
            .SelectMany(project => project.Documents.Select(path => (File: repository.Relative(path), project.FilePath)))
            .Where(each => each.File is not null).Distinct()
            .SelectMany(each => compile.Wiring.Started.Where(one => one.Compiles.Contains(each.FilePath)).Select(one => (File: each.File!, Project: one)))
            .Distinct()
            .ToLookup(each => each.File, each => each.Project, StringComparer.Ordinal);
    }

    /// <summary>Null where the projects that run the file fill the base with no component, or with more than one.</summary>
    public string? Component(string file, BaseValue? value)
    {
        if (value is null) return null;
        var host = value.Host?.Split(':')[0];
        var found = started[file].SelectMany(project =>
                value.Settings.SelectMany(read =>
                {
                    var spec = profile.Resources[read.Entry];
                    return project.Settings.Where(fill => string.Equals(spec.Written(fill.Name), spec.Written(read.Name), StringComparison.OrdinalIgnoreCase));
                })
                .Concat(project.Names.Where(fill => string.Equals(fill.Name, host, StringComparison.OrdinalIgnoreCase))))
            .Select(fill => fill.Component).Distinct().ToList();
        return found.Count == 1 ? found[0] : null;
    }
}
