namespace Azimuth.Graph.DotNet;

/// <summary>The declarations of the members of every file, to read what a member's own code names.</summary>
sealed class Members(List<FileRecord> files)
{
    readonly ILookup<string, (FileRecord File, Declaration Declaration)> declarations =
        files.SelectMany(file => file.Declarations.Select(declaration => (File: file, Declaration: declaration))).ToLookup(each => each.Declaration.Symbol);

    public IEnumerable<(FileRecord File, Declaration Declaration)> Declarations(string symbol) => declarations[symbol];

    public static bool Within(int start, int length, int outerStart, int outerLength) =>
        start >= outerStart && (long)start + length <= (long)outerStart + outerLength;

    public static IEnumerable<Reference> References(FileRecord file, int start, int length) =>
        file.References.Where(reference => Within(reference.Start, reference.Length, start, length));
}
