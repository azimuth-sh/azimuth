using System.Text.RegularExpressions;

namespace Azimuth.Graph.DotNet;

sealed class Unit
{
    public required Kind Kind { get; init; }
    public required string Name { get; init; }
    public SortedDictionary<string, (int First, int Last)> Files { get; } = new(StringComparer.Ordinal);
    public TypeArgument? ReachedWithType { get; set; }

    public void Add(string file, int first, int last) =>
        Files[file] = Files.TryGetValue(file, out var known) ? (Math.Min(known.First, first), Math.Max(known.Last, last)) : (first, last);
}

/// <summary>A top-level type of the area with each place that declares it.</summary>
sealed record DeclaredType(string Key, List<(FileRecord File, TopType Type)> Parts);

sealed class Units
{
    readonly Dictionary<(string Kind, string Name), Unit> units = [];
    readonly Dictionary<(string Type, string File), Unit> ofTypeInFile = [];
    readonly Dictionary<string, List<Unit>> ofType = [];
    readonly Dictionary<string, Unit> ofFile = new(StringComparer.Ordinal);

    public SortedSet<string> Unclaimed { get; } = new(StringComparer.Ordinal);
    public IEnumerable<Unit> All => units.Values;

    public Units(Profile profile, List<FileRecord> area, Matching matching)
    {
        var byKey = new Dictionary<string, DeclaredType>();
        var types = new List<DeclaredType>();
        foreach (var file in area)
            foreach (var type in file.Types)
            {
                if (!byKey.TryGetValue(type.Key, out var declared))
                {
                    byKey[type.Key] = declared = new DeclaredType(type.Key, []);
                    types.Add(declared);
                }

                declared.Parts.Add((file, type));
            }

        foreach (var declared in types) Claim(declared, profile.Kinds, matching);
        foreach (var file in area.Where(file => file.Loose)) ClaimFile(file.Path, file.Lines, profile.Kinds);

        foreach (var file in area.Where(file => !units.Values.Any(unit => unit.Files.ContainsKey(file.Path))))
            Unclaimed.Add(file.Path);
    }

    void Claim(DeclaredType declared, List<Kind> kinds, Matching matching)
    {
        var remaining = declared.Parts.ToList();
        foreach (var kind in kinds)
        {
            if (remaining.Count == 0) return;
            var candidates = kind.Paths.Length == 0 ? remaining : remaining.Where(part => kind.TryMatchPath(part.File.Path, out _)).ToList();
            if (candidates.Count == 0) continue;
            if (!matching.Code(kind, declared, candidates, out var argument)) continue;
            var claimed = kind.NamesFile ? candidates : remaining.ToList();
            foreach (var part in claimed)
            {
                var file = (kind.NamesFile ? part : candidates[0]).File.Path;
                kind.TryMatchPath(file, out var path);
                var unit = UnitFor(kind, Name(kind, declared.Parts[0].Type.Name, file, path, argument?.Name));
                unit.Add(part.File.Path, part.Type.FirstLine, part.Type.LastLine);
                if (kind.ReachedWith) unit.ReachedWithType ??= argument;
                ofTypeInFile[(declared.Key, part.File.Path)] = unit;
                if (!ofType.TryGetValue(declared.Key, out var holding)) ofType[declared.Key] = holding = [];
                if (!holding.Contains(unit)) holding.Add(unit);
                remaining.Remove(part);
            }
        }
    }

    /// <summary>A file that the compiler does not read, which only a kind that matches by path alone can claim.</summary>
    public void ReadFile(string file, int lines, List<Kind> kinds)
    {
        ClaimFile(file, lines, kinds);
        if (!ofFile.ContainsKey(file)) Unclaimed.Add(file);
    }

    void ClaimFile(string file, int lines, List<Kind> kinds)
    {
        foreach (var kind in kinds.Where(kind => kind.MatchesByPathAlone))
        {
            if (!kind.TryMatchPath(file, out var path)) continue;
            var unit = UnitFor(kind, Name(kind, null, file, path, null));
            unit.Add(file, 1, lines);
            ofFile[file] = unit;
            return;
        }
    }

    Unit UnitFor(Kind kind, string name)
    {
        if (!units.TryGetValue((kind.Name, name), out var unit)) units[(kind.Name, name)] = unit = new Unit { Kind = kind, Name = name };
        return unit;
    }

    static string Name(Kind kind, string? type, string file, Match? path, string? argument)
    {
        var name = kind.UnitName.Replace("{file}", file).Replace("{type}", type ?? "").Replace("{T}", argument ?? "");
        return Regex.Replace(name, @"\{(\w+)\}", capture => path?.Groups[capture.Groups[1].Value] is { Success: true } group ? group.Value : capture.Value);
    }

    /// <summary>The unit that holds code of a file of the area, by the top-level type around it.</summary>
    public Unit? Holding(string file, string? holder) => holder is null ? ofFile.GetValueOrDefault(file) : ofTypeInFile.GetValueOrDefault((holder, file));

    public Unit? OfFile(string file) => ofFile.GetValueOrDefault(file);

    /// <summary>The unit of a type, or of its part in the file when the type makes a unit for each file.</summary>
    public Unit? OfType(string key, string? file = null)
    {
        if (file is not null && ofTypeInFile.TryGetValue((key, file), out var exact)) return exact;
        return ofType.GetValueOrDefault(key)?[0];
    }
}
