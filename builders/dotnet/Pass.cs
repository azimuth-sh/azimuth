using Microsoft.CodeAnalysis;

namespace Azimuth.Graph.DotNet;

/// <summary>The records of every file of the compiled projects, read cold or from the cache.</summary>
sealed class Pass(Repository repository, Profile profile)
{
    // Other files use these without writing their names, so an index of names does not find the users.
    static readonly string[] UsedUnnamed =
    [
        "GetEnumerator", "GetAsyncEnumerator", "MoveNext", "MoveNextAsync", "Current", "GetAwaiter", "GetResult", "IsCompleted", "OnCompleted",
        "Deconstruct", "Dispose", "DisposeAsync",
    ];

    static readonly string[] UsedByNoName = ["global-using", "assembly-attribute", "operator", "conversion", "indexer"];

    /// <summary>A change that only a full pass reads right.</summary>
    sealed class NeedsFullPass(string reason) : Exception(reason);

    public async Task<(CompileInputs Compile, FileRecord[] Files)> Run(string? folder, CacheMeta meta)
    {
        var reason = "no cache folder was given";
        if (folder is not null && Cache.Load(folder, meta, out reason) is { } cached)
        {
            try
            {
                return Warm(cached);
            }
            catch (NeedsFullPass fault)
            {
                reason = fault.Message;
            }
        }

        Console.Error.WriteLine($"full pass: {reason}");
        return await Full();
    }

    async Task<(CompileInputs, FileRecord[])> Full()
    {
        // Taken before the compiler reads the files, so that an edit during the pass is seen by the next one.
        var earlier = Projects.ScanFolder(repository.Root).ToDictionary(path => path, Cache.DigestOfFile, StringComparer.Ordinal);
        var loaded = await Projects.Load(repository, profile.Solution);
        var files = new SortedDictionary<string, FileRecord>(StringComparer.Ordinal);
        for (var index = 0; index < loaded.Inputs.Projects.Length; index++)
        {
            var compilation = loaded.Compilations[index];
            var trees = compilation.SyntaxTrees.ToLookup(tree => tree.FilePath, StringComparer.Ordinal);
            foreach (var path in loaded.Inputs.Projects[index].Documents)
            {
                if (repository.Relative(path) is not { } relative || files.ContainsKey(relative)) continue;
                var tree = trees[path].FirstOrDefault() ?? throw new BuilderFailure($"`{relative}` has no syntax tree");
                files[relative] = Extraction.Read(repository, profile, compilation.GetSemanticModel(tree), tree, relative, earlier.GetValueOrDefault(path) ?? Cache.DigestOfFile(path));
            }
        }

        var digests = files.ToDictionary(pair => pair.Key, pair => pair.Value.Digest, StringComparer.Ordinal);
        return (loaded.Inputs, files.Values.Select(file => WithDigests(file, digests)).ToArray());
    }

    static FileRecord WithDigests(FileRecord file, Dictionary<string, string> digests) =>
        file with { Referenced = file.Referenced.Keys.ToDictionary(path => path, path => digests.GetValueOrDefault(path, ""), StringComparer.Ordinal) };

    (CompileInputs, FileRecord[]) Warm(Cached cached)
    {
        var compile = Refreshed(cached.Compile);
        var documents = new SortedDictionary<string, (int Project, string Path)>(StringComparer.Ordinal);
        for (var index = 0; index < compile.Projects.Length; index++)
            foreach (var path in compile.Projects[index].Documents)
                if (repository.Relative(path) is { } relative)
                    documents.TryAdd(relative, (index, path));

        var before = cached.Files.ToDictionary(file => file.Path, StringComparer.Ordinal);
        var digests = documents.ToDictionary(pair => pair.Key, pair => Cache.DigestOfFile(pair.Value.Path), StringComparer.Ordinal);
        var compilations = new Compilations(compile.Projects);
        var bound = new Dictionary<string, FileRecord>(StringComparer.Ordinal);
        void Bind(string file)
        {
            var (project, path) = documents[file];
            var compilation = compilations.Of(project);
            var tree = compilation.SyntaxTrees.First(tree => tree.FilePath == path);
            bound[file] = Extraction.Read(repository, profile, compilation.GetSemanticModel(tree), tree, file, digests[file]);
        }

        var changed = documents.Keys.Where(file => !before.TryGetValue(file, out var known) || known.Digest != digests[file]).ToList();
        var deleted = before.Keys.Where(file => !documents.ContainsKey(file)).ToList();
        foreach (var file in changed) Bind(file);

        var dirty = Affected(cached, before, bound, changed.Concat(deleted).ToList());
        // A file of another area gives its lines to the files that reference it.
        dirty.UnionWith(before.Values
            .Where(file => file.Referenced.Any(used => !digests.TryGetValue(used.Key, out var now) || now != used.Value))
            .Select(file => file.Path));
        foreach (var file in dirty.Where(file => documents.ContainsKey(file) && !bound.ContainsKey(file)).ToList()) Bind(file);

        var files = documents.Keys.Select(file => bound.TryGetValue(file, out var fresh) ? WithDigests(fresh, digests) : before[file]).ToArray();
        Console.Error.WriteLine($"warm pass: {bound.Keys.Count(repository.InArea)} of {documents.Keys.Count(repository.InArea)} files bound");
        return (compile, files);
    }

    /// <summary>The compile inputs with the files that were added and deleted since they were cached.</summary>
    CompileInputs Refreshed(CompileInputs compile)
    {
        foreach (var (path, digest) in compile.Written)
            if (!File.Exists(path) || Cache.DigestOfFile(path) != digest)
                throw new NeedsFullPass($"a file that a build wrote changed: {path}");
        foreach (var appHost in compile.Wiring.AppHosts)
            if (appHost.Files.Any(file => !File.Exists(file.Key) || Cache.DigestOfFile(file.Key) != file.Value)
                || Projects.Scan(appHost.Project, appHost.Outside).Any(file => !appHost.Files.ContainsKey(file)))
                throw new NeedsFullPass($"the AppHost changed: {Path.GetRelativePath(repository.Root, appHost.Project)}");
        foreach (var reference in compile.Projects.SelectMany(project => project.References))
            if (!File.Exists(reference.Path))
                throw new NeedsFullPass($"an assembly is gone: {reference.Path}");
        var configs = Projects.Configs(compile.Projects);
        var config = configs.Keys.Union(compile.Configs.Keys).Order(StringComparer.Ordinal)
            .FirstOrDefault(file => configs.GetValueOrDefault(file) != compile.Configs.GetValueOrDefault(file));
        if (config is not null) throw new NeedsFullPass($"the project setup changed: {Path.GetRelativePath(repository.Root, config)}");

        var others = compile.Others.Select(other =>
        {
            var scan = Projects.Scan(other.FilePath, other.Outside);
            var added = scan.Except(other.Scan, StringComparer.Ordinal)
                .Where(file => repository.Relative(file) is { } relative && repository.InArea(relative)).ToList();
            if (added.Count > 0 && added.Any(Projects.Compiled(other.FilePath).Contains))
                throw new NeedsFullPass($"a project now holds a file of the area: {other.FilePath}");
            return other with { Scan = scan };
        }).ToArray();

        var projects = compile.Projects.Select(project =>
        {
            var scan = Projects.Scan(project.FilePath, project.Outside);
            var added = scan.Except(project.Scan, StringComparer.Ordinal).ToList();
            var documents = project.Documents.Where(File.Exists).ToList();
            if (added.Count > 0)
            {
                var compiled = added.Where(Projects.Compiled(project.FilePath).Contains).ToList();
                // No record holds a file outside the repository, so a later change of it would go unseen.
                if (compiled.Find(file => repository.Relative(file) is null) is { } unrecorded)
                    throw new NeedsFullPass($"a project now compiles a file outside the repository: {unrecorded}");
                documents.AddRange(compiled);
            }
            return project with { Documents = documents.ToArray(), Scan = scan };
        }).ToArray();
        return compile with { Projects = projects, Others = others };
    }

    /// <summary>The files that must be bound again because a declaration changed.</summary>
    static HashSet<string> Affected(
        Cached cached, Dictionary<string, FileRecord> before, Dictionary<string, FileRecord> bound, List<string> changed)
    {
        var names = new HashSet<string>(StringComparer.Ordinal);
        var types = new HashSet<string>(StringComparer.Ordinal);
        var shapes = cached.Files.Concat(bound.Values).SelectMany(file => file.Shapes).ToLookup(shape => shape.FullName);

        IEnumerable<string> MembersOf(string type, HashSet<string> visited) =>
            visited.Add(type) ? shapes[type].SelectMany(shape => shape.Members.Concat(shape.Bases.SelectMany(above => MembersOf(above, visited)))) : [];

        foreach (var path in changed)
        {
            var was = before.GetValueOrDefault(path);
            var now = bound.GetValueOrDefault(path);
            if (was?.Generating == true || now?.Generating == true) throw new NeedsFullPass($"a source generator reads {path}");

            var left = was?.Signatures.ToHashSet() ?? [];
            var right = now?.Signatures.ToHashSet() ?? [];
            left.SymmetricExceptWith(right);
            foreach (var signature in left)
            {
                if (UsedByNoName.Contains(signature.Kind)) throw new NeedsFullPass($"{path} changed a {signature.Kind}");
                var declared = signature.Name.Split(' ');
                if (declared.FirstOrDefault(UsedUnnamed.Contains) is { } unnamed) throw new NeedsFullPass($"{path} changed {unnamed}, which files use without writing it");
                foreach (var name in declared)
                {
                    names.Add(name);
                    // An attribute is written without the end of its name.
                    if (name.EndsWith("Attribute", StringComparison.Ordinal)) names.Add(name[..^"Attribute".Length]);
                }
            }

            var old = was?.Shapes.ToLookup(shape => shape.Key);
            var current = now?.Shapes.ToLookup(shape => shape.Key);
            var keys = (was?.Shapes ?? []).Concat(now?.Shapes ?? []).Select(shape => shape.Key).Distinct().ToList();
            if (left.Count > 0) types.UnionWith(keys);
            foreach (var key in keys)
            {
                if (old?[key].FirstOrDefault() is not { } first || current?[key].FirstOrDefault() is not { } second) continue;
                if (first.Bases.SequenceEqual(second.Bases)) continue;
                foreach (var above in first.Bases.Concat(second.Bases)) names.UnionWith(MembersOf(above, []));
                // What a derived type inherits changed with the base of this one.
                var derived = new Queue<string>([first.FullName]);
                var visited = new HashSet<string>();
                while (derived.TryDequeue(out var type))
                    foreach (var shape in shapes.SelectMany(group => group).Where(shape => shape.Bases.Contains(type)))
                        if (visited.Add(shape.FullName))
                        {
                            derived.Enqueue(shape.FullName);
                            names.Add(shape.FullName.Split('.')[^1]);
                        }
            }
        }

        var affected = new HashSet<string>(StringComparer.Ordinal);
        foreach (var name in names)
            if (cached.Names.TryGetValue(name, out var mentioning))
                affected.UnionWith(mentioning);
        // Each part of a partial type carries what the whole type declares.
        affected.UnionWith(cached.Files.Where(file => file.Shapes.Any(shape => types.Contains(shape.Key))).Select(file => file.Path));
        return affected;
    }
}
