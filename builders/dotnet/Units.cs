using System.Text.RegularExpressions;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

sealed class Unit
{
    public required Kind Kind { get; init; }
    public required string Name { get; init; }
    public SortedDictionary<string, (int First, int Last)> Files { get; } = new(StringComparer.Ordinal);
    public ITypeSymbol? ReachedWithType { get; set; }

    public void Add(string file, int first, int last) =>
        Files[file] = Files.TryGetValue(file, out var known) ? (Math.Min(known.First, first), Math.Max(known.Last, last)) : (first, last);
}

/// <summary>A top-level type of the area with each place that declares it.</summary>
sealed record DeclaredType(INamedTypeSymbol Symbol, List<(CodeFile File, SyntaxNode Node)> Parts);

sealed class Units
{
    readonly Dictionary<(string Kind, string Name), Unit> units = [];
    readonly Dictionary<(string Type, string File), Unit> ofTypeInFile = [];
    readonly Dictionary<string, List<Unit>> ofType = [];
    readonly Dictionary<string, Unit> ofFile = new(StringComparer.Ordinal);

    public List<DeclaredType> Types { get; } = [];
    public SortedSet<string> Unclaimed { get; } = new(StringComparer.Ordinal);
    public IEnumerable<Unit> All => units.Values;

    public Units(Repository repository, Profile profile, List<CodeFile> files, StartUp startUp)
    {
        var byKey = new Dictionary<string, DeclaredType>();
        var loose = new List<CodeFile>();
        foreach (var file in files.Where(file => file.InArea))
        {
            var root = file.Tree.GetRoot();
            var declarations = Symbols.TopLevelTypes(root).ToList();
            if (declarations.Count == 0 || root.ChildNodes().OfType<GlobalStatementSyntax>().Any()) loose.Add(file);
            foreach (var node in declarations)
            {
                if (file.Model.GetDeclaredSymbol(node) is not INamedTypeSymbol symbol) continue;
                if (!byKey.TryGetValue(Symbols.Key(symbol), out var declared))
                {
                    byKey[Symbols.Key(symbol)] = declared = new DeclaredType(symbol, []);
                    Types.Add(declared);
                }

                declared.Parts.Add((file, node));
            }
        }

        var matching = new Matching(repository, files, startUp);
        foreach (var declared in Types) Claim(declared, profile.Kinds, matching);
        foreach (var file in loose) ClaimFile(file, profile.Kinds);

        foreach (var file in files.Where(file => file.InArea && !units.Values.Any(unit => unit.Files.ContainsKey(file.Path))))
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
                var unit = UnitFor(kind, Name(kind, declared.Symbol.Name, file, path, argument?.Name));
                unit.Add(part.File.Path, Symbols.FirstLineOf(part.Node), Symbols.LastLineOf(part.Node));
                if (kind.ReachedWith) unit.ReachedWithType ??= argument;
                var key = Symbols.Key(declared.Symbol);
                ofTypeInFile[(key, part.File.Path)] = unit;
                if (!ofType.TryGetValue(key, out var holding)) ofType[key] = holding = [];
                if (!holding.Contains(unit)) holding.Add(unit);
                remaining.Remove(part);
            }
        }
    }

    void ClaimFile(CodeFile file, List<Kind> kinds)
    {
        foreach (var kind in kinds.Where(kind => kind.MatchesByPathAlone))
        {
            if (!kind.TryMatchPath(file.Path, out var path)) continue;
            var unit = UnitFor(kind, Name(kind, null, file.Path, path, null));
            var lines = file.Tree.GetText().Lines;
            // A text that ends with a line break has one more, empty line after its last one.
            unit.Add(file.Path, 1, lines[^1].Span.IsEmpty ? Math.Max(1, lines.Count - 1) : lines.Count);
            ofFile[file.Path] = unit;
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

    /// <summary>The unit that holds the code at a node of a file of the area.</summary>
    public Unit? Holding(CodeFile file, SyntaxNode node)
    {
        var top = node.AncestorsAndSelf().FirstOrDefault(Symbols.IsTopLevelType);
        if (top is null) return ofFile.GetValueOrDefault(file.Path);
        return file.Model.GetDeclaredSymbol(top) is INamedTypeSymbol type ? ofTypeInFile.GetValueOrDefault((Symbols.Key(type), file.Path)) : null;
    }

    public Unit? OfFile(string file) => ofFile.GetValueOrDefault(file);

    /// <summary>The unit of a type, or of its part in the file when the type makes a unit for each file.</summary>
    public Unit? OfType(INamedTypeSymbol type, string? file = null)
    {
        var key = Symbols.Key(Symbols.Top(type));
        if (file is not null && ofTypeInFile.TryGetValue((key, file), out var exact)) return exact;
        return ofType.GetValueOrDefault(key)?[0];
    }
}
