namespace Azimuth.Graph.DotNet;

sealed record Options(string Root, IReadOnlyList<string> Profiles, string ProjectFile, string? Cache, string Area)
{
    public static Options? Read(string[] args)
    {
        string? root = null, projectFile = null, cache = null, area = null;
        var profiles = new List<string>();
        for (var index = 0; index < args.Length; index += 2)
        {
            if (index + 1 == args.Length) return null;
            var value = args[index + 1];
            switch (args[index])
            {
                case "--root": root = value; break;
                case "--profile": profiles.Add(value); break;
                case "--project-file": projectFile = value; break;
                case "--cache": cache = value; break;
                case "--area": area = value; break;
                default: return null;
            }
        }

        if (root is null || profiles.Count == 0 || projectFile is null || area is null) return null;
        var full = Path.GetFullPath(root).TrimEnd(Path.DirectorySeparatorChar);
        return new Options(full, profiles, Path.GetFullPath(projectFile, full), cache, area);
    }
}

/// <summary>A fault that ends the builder with a message and no document.</summary>
sealed class BuilderFailure(string message) : Exception(message);
