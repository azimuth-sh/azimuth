namespace Azimuth.Graph.DotNet;

// What one file says once its names are bound. The cache keeps these records, and every pass derives the document from them alone.

/// <summary>A place in the repository.</summary>
sealed record Place(string File, int Line);

/// <summary>A type argument, for `{T}` and `reached_with`.</summary>
sealed record TypeArgument(string Name, string? Key, Place? Place);

sealed record InterfaceUse(string Name, TypeArgument? Argument);

/// <summary>One declaration of a top-level type, with what the `match` of a kind reads.</summary>
sealed record TopType(
    string Key, string Name, int FirstLine, int LastLine, InterfaceUse[] Interfaces, string[] Bases, string[] NestedInterfaces, string[] MethodAttributes);

/// <summary>One declaration of any type, with its bases, the names of its members and the entities of its `DbSet`s.</summary>
sealed record TypeShape(string Key, string FullName, bool Declared, string[] Bases, string[] Members, string[] DbSets);

/// <summary>Where a name leads, before units are known.</summary>
sealed record Destination(string Symbol, string TypeKey, bool TopLevelStatements, string? Member, bool IsMethod, string File, int Line);

/// <summary>A name that binds to a symbol.</summary>
sealed record Reference(int Start, int Length, int Line, string? Holder, string? Property, string? Definition, Destination? To);

/// <summary>The text of a member's declaration.</summary>
sealed record Declaration(string Symbol, int Start, int Length);

sealed record Span(int Start, int Length);

/// <summary>A call, as far as start-up reads it.</summary>
sealed record Invocation(int Start, int Length, string Definition, string Method, string? First, string? Second);

sealed record Base(string TopKey, string TypeKey, string Face, string? FaceKey, Place? Place, string[] Given, MemberName[] Members, int? NamedLine, int Line, int Start);

sealed record MemberName(string Symbol, string Name);

/// <summary>The prefixes that a route group may have: fixed, one more group around others, or those passed to a parameter.</summary>
sealed record Prefix(string[]? Fixed, string? Group = null, Prefix? Inner = null, string[]? Methods = null, int Ordinal = 0);

sealed record RouteCall(int Line, string? Holder, string? Pattern, string[] Verbs, Prefix Receiver, bool Handled, string? HandlerFile, string? HandlerKey, Span[] Registers);

/// <summary>A call that registers its method only when it takes a group with a prefix.</summary>
sealed record PassedGroup(Prefix[] Passed, Span[] Registers);

sealed record PassedPrefix(string Method, int Ordinal, Prefix Prefix);

sealed record TestMethod(string? Holder, int FirstLine, int LastLine, int Start, int Length);

sealed record FactSite(string Fact, string? InRole, string? NestedInKind, int Line, string? Holder, Dictionary<string, string> Columns);

/// <summary>A part of a text: fixed, or filled at run time.</summary>
sealed record Piece(string? Text, Variable? Var);

/// <summary>`Name` is shown in an address and a `base` picks out `Base`. `Bound` is what a local was given.</summary>
sealed record Variable(string? Name, string? Base, int? Parameter, Piece[]? Bound, BaseValue? Holds = null);

sealed record Argument(Piece[]? Template, string? Word);

sealed record ChainCall(string Name, string? Word);

/// <summary>A call. `Entries` are the positions of the `[[need]]` entries that may pick it out.</summary>
sealed record CallSite(
    int Start, int Length, int Line, string? Holder, string? Function, string? Called, int Shift, bool InLoop, string Name, int[] Entries,
    Argument?[] Arguments, ChainCall[] Chain, ClientBase? Client);

/// <summary>What a declaration says to other files. A body is no part of it.</summary>
sealed record Signature(string Kind, string Name, string Text);

sealed record FileRecord
{
    public required string Path { get; init; }
    public required string Digest { get; init; }
    public string? Error { get; init; }
    public bool Loose { get; init; }
    public bool TopLevelStatements { get; init; }
    public bool Generating { get; init; }
    public int Lines { get; init; }
    public TopType[] Types { get; init; } = [];
    public TypeShape[] Shapes { get; init; } = [];
    public Reference[] References { get; init; } = [];
    public Declaration[] Declarations { get; init; } = [];
    public Invocation[] Invocations { get; init; } = [];
    public Span[] MainMethods { get; init; } = [];
    public Base[] Bases { get; init; } = [];
    public RouteCall[] Routes { get; init; } = [];
    public PassedGroup[] Groups { get; init; } = [];
    public PassedPrefix[] Prefixes { get; init; } = [];
    public TestMethod[] Tests { get; init; } = [];
    public CallSite[] Calls { get; init; } = [];
    public FactSite[] Facts { get; init; } = [];
    public FactSite[] Resources { get; init; } = [];
    public Signature[] Signatures { get; init; } = [];
    public string[] Mentions { get; init; } = [];
    /// <summary>The digests of the files of other areas that this file references.</summary>
    public Dictionary<string, string> Referenced { get; init; } = [];
}
