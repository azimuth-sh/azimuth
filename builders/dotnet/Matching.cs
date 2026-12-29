namespace Azimuth.Graph.DotNet;

/// <summary>Whether a type meets the keys of a kind's `match` that read code.</summary>
sealed class Matching(Repository repository, List<FileRecord> files, StartUp startUp)
{
    readonly ILookup<string, TypeShape> shapes = files.SelectMany(file => file.Shapes).ToLookup(shape => shape.FullName);
    readonly Dictionary<string, HashSet<string>> entities = [];

    /// <param name="argument">The type argument of the implemented interface, for `{T}` and `reached_with`.</param>
    public bool Code(Kind kind, DeclaredType declared, List<(FileRecord File, TopType Type)> parts, out TypeArgument? argument)
    {
        var type = declared.Parts[0].Type;
        argument = null;
        TypeArgument? implemented = null;
        foreach (var (key, value) in kind.Match)
        {
            var names = Toml.Strings(value);
            var holds = key switch
            {
                "path" => true,
                "any_type" => value is true,
                "implements" => (implemented = type.Interfaces.FirstOrDefault(face => names.Contains(face.Name))?.Argument) is not null
                    || type.Interfaces.Any(face => names.Contains(face.Name)),
                "nested_implements" => type.NestedInterfaces.Any(names.Contains),
                "derives_from" => type.Bases.Any(names.Contains),
                "method_attribute" => type.MethodAttributes.Any(names.Contains),
                "dbset_of" => names.Any(context => Entities(context).Contains(declared.Key)),
                "run_by_start_up" => value is true && startUp.Runs(declared.Key),
                "bound_as_options" => value is true && startUp.BindsAsOptions(declared.Key),
                "under_suite_path" => value is true && parts.Any(part => repository.SuitePaths.Any(suite => Repository.IsUnder(part.File.Path, suite))),
                _ => false,
            };
            if (!holds) return false;
        }

        argument = implemented
            ?? (kind.Match.ContainsKey("implements") ? null : type.Interfaces.FirstOrDefault(face => face.Argument is not null)?.Argument);
        return true;
    }

    /// <summary>The types that a `DbSet` of the context holds, its own or of a base of it.</summary>
    HashSet<string> Entities(string context)
    {
        if (entities.TryGetValue(context, out var known)) return known;
        var found = entities[context] = [];
        var visited = new HashSet<string>();
        var queue = new Queue<string>([context]);
        while (queue.TryDequeue(out var name))
        {
            if (!visited.Add(name)) continue;
            foreach (var shape in shapes[name])
            {
                found.UnionWith(shape.DbSets);
                foreach (var above in shape.Bases) queue.Enqueue(above);
            }
        }

        return found;
    }
}
