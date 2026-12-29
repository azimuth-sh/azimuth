using System.Text;
using System.Text.RegularExpressions;

namespace Azimuth.Graph.DotNet;

sealed record Need(Unit Unit, string Kind, string Address, string Finder, string File, int Line);

sealed record Unread(Unit Unit, string Finder, string File, int Line, string Reason);

/// <summary>The calls that a `[[need]]` entry picks out, with the method and path they state.</summary>
sealed class Needs
{
    static readonly string[] Methods = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];

    /// <summary>A call and the entries that may pick it out.</summary>
    sealed record Sent(CallSite Site, NeedSpec[] Entries);

    /// <summary>A need or an unread call with the place of the call that states its path.</summary>
    sealed record Placed<T>(string File, int Start, T Entry);

    readonly Units units;
    readonly WiredBases wired;
    /// <summary>The calls of the area by the function they call.</summary>
    readonly ILookup<string, (FileRecord File, CallSite Site)> callers;
    readonly List<Placed<Need>> needs = [];
    readonly List<Placed<Unread>> unread = [];

    public IEnumerable<Need> All => needs.Select(each => each.Entry);
    public IEnumerable<Unread> NotRead => unread.Select(each => each.Entry);

    public Needs(Profile profile, Units units, List<FileRecord> area, WiredBases wired)
    {
        this.units = units;
        this.wired = wired;
        callers = area.SelectMany(file => file.Calls.Where(site => site.Called is not null).Select(site => (File: file, Site: site)))
            .ToLookup(each => each.Site.Called!);
        foreach (var file in area)
            foreach (var site in file.Calls)
            {
                if (site.Entries.Length == 0) continue;
                var side = units.Holding(file.Path, site.Holder)?.Kind.Side;
                var entries = site.Entries.Select(index => profile.Needs[index]).Where(entry => entry.FromSide is null || entry.FromSide == side).ToArray();
                if (entries.Length == 0) continue;
                // Entries may name other positions, and one that picks by address matches only what its own position states.
                // Where no position gives a match, an entry that picks by call still picks this one out, and reports it as unread.
                var at = (entries.FirstOrDefault(entry => Picks(entry, site)) ?? entries.FirstOrDefault(ByCall) ?? entries[0]).RouteArgument;
                var sent = new Sent(site, entries.Where(entry => entry.RouteArgument == at).ToArray());
                State(sent, file, site, At(site, at)?.Template, site.InLoop, []);
            }

        // A helper's caller may be picked out by itself too, and then the helper has read it.
        var read = needs.Select(need => (need.File, need.Start)).ToHashSet();
        unread.RemoveAll(call => read.Contains((call.File, call.Start)));
        // Two calls of one helper state one need at their caller.
        var seen = new HashSet<Need>();
        needs.RemoveAll(need => !seen.Add(need.Entry));
        needs.Sort((left, right) => Order(left.File, left.Start, right.File, right.Start));
        unread.Sort((left, right) => Order(left.File, left.Start, right.File, right.Start));
    }

    static Argument? At(CallSite site, int position) => position >= 0 && position < site.Arguments.Length ? site.Arguments[position] : null;

    static bool ByCall(NeedSpec entry) => entry.Base is null && entry.Host is null;

    static bool ByAddress(NeedSpec entry, Addresses.Stated read) =>
        (entry.Base is null || entry.Base == read.Base) && (entry.Host is null || entry.Host == read.Host);

    static bool Picks(NeedSpec entry, CallSite site) =>
        At(site, entry.RouteArgument) is { } argument
        && (ByCall(entry) || argument.Template is { } template && Addresses.Read(template, site.Client) is { } read && (read.Parameter is not null || ByAddress(entry, read)));

    static int Order(string file, int start, string otherFile, int otherStart) =>
        string.CompareOrdinal(file, otherFile) is var byFile && byFile != 0 ? byFile : start.CompareTo(otherStart);

    /// <summary>The addresses and the unread places of the calls that stand in the given spans.</summary>
    public (string[] Addresses, (string File, int Line)[] NotRead) Within(IReadOnlyCollection<(string File, int Start, int Length)> spans)
    {
        bool Held(string file, int start) => spans.Any(span => span.File == file && start >= span.Start && start < span.Start + span.Length);
        return (needs.Where(need => Held(need.File, need.Start)).Select(need => need.Entry.Address).Distinct().Order(StringComparer.Ordinal).ToArray(),
            unread.Where(call => Held(call.File, call.Start)).Select(call => (call.File, call.Entry.Line)).Distinct().ToArray());
    }

    /// <summary>Reads the path that `stating` passes, which is the call itself or a caller of the helper that holds it.</summary>
    void State(Sent sent, FileRecord file, CallSite stating, Piece[]? template, bool inLoop, HashSet<(string, int)> visited)
    {
        var read = template is null ? null : Addresses.Read(template, sent.Site.Client);
        // An entry that picks calls out by their address cannot pick out one that is not read.
        var byCall = sent.Entries.FirstOrDefault(ByCall);
        if (read is null)
        {
            if (byCall is not null) Leave(sent, file, stating, byCall, "the path cannot be read");
            return;
        }

        if (read.Parameter is { } parameter)
        {
            var given = stating.Function is null ? [] : callers[stating.Function].ToList();
            if (given.Count == 0 && byCall is not null) Leave(sent, file, stating, byCall, "no caller states the path");
            foreach (var (callerFile, caller) in given)
            {
                if (!visited.Add((callerFile.Path, caller.Start))) continue;
                var at = parameter - caller.Shift;
                var passed = At(caller, at)?.Template;
                State(sent, callerFile, caller, passed is null ? null : Addresses.Passed(template!, parameter, passed), inLoop || caller.InLoop, visited);
                visited.Remove((callerFile.Path, caller.Start));
            }

            return;
        }

        var entry = sent.Entries.FirstOrDefault(entry => ByAddress(entry, read));
        if (entry is null) return;
        if (inLoop)
        {
            Leave(sent, file, stating, entry, "the call stands in a loop");
            return;
        }

        var (verb, noVerb) = Verb(sent.Site, entry);
        if (verb is null)
        {
            Leave(sent, file, stating, entry, noVerb!);
            return;
        }

        var (path, noPath) = Addresses.Path(read.Path, entry.Address);
        if (path is null)
        {
            Leave(sent, file, stating, entry, noPath!);
            return;
        }

        if ((entry.Component ?? wired.Component(file.Path, read.Holds)) is not { } component)
        {
            Leave(sent, file, stating, entry, "neither the entry nor the wiring gives the component");
            return;
        }

        if (units.Holding(file.Path, stating.Holder) is { } unit)
            needs.Add(new Placed<Need>(file.Path, stating.Start, new Need(unit, entry.Kind, $"{component}: {verb} {path}", entry.Name, file.Path, stating.Line)));
    }

    void Leave(Sent sent, FileRecord file, CallSite stating, NeedSpec entry, string reason)
    {
        if (units.Holding(file.Path, stating.Holder) is { } unit)
            unread.Add(new Placed<Unread>(file.Path, stating.Start, new Unread(unit, entry.Name, file.Path, stating.Line, reason)));
    }

    static (string? Verb, string? Reason) Verb(CallSite site, NeedSpec entry)
    {
        static string? Known(string? word) => word is not null && Methods.Contains(word.ToUpperInvariant()) ? word.ToUpperInvariant() : null;

        if (entry.VerbArgument is { } at)
        {
            var given = Known(At(site, at)?.Word);
            return (given, given is null ? "the method argument cannot be read" : null);
        }

        if (entry.VerbCall is { } call)
        {
            if (site.Chain.FirstOrDefault(each => each.Name == call) is { } written)
            {
                var chained = Known(written.Word);
                return (chained, chained is null ? "the method of the chain cannot be read" : null);
            }
        }
        else if (Known(FirstWord(site.Name)) is { } named) return (named, null);

        return entry.Verb is { } verb ? (verb.ToUpperInvariant(), null) : (null, "the call names no method");
    }

    /// <summary>The word that a name starts with, in Pascal, camel or snake case.</summary>
    static string FirstWord(string name) => Regex.Match(name, "^([A-Z]+(?=[A-Z][a-z]|_|$)|[A-Z]?[a-z]+)").Value;
}

/// <summary>The text of an address as the code states it: fixed text and the parts that are filled at run time.</summary>
static class Addresses
{
    /// <summary>A path, or with `Parameter` a path that starts with a parameter of the function that holds the call.</summary>
    public sealed record Stated(string? Base, string? Host, Piece[] Path, int? Parameter, BaseValue? Holds = null);

    static List<Piece> Joined(IEnumerable<Piece> pieces)
    {
        var found = new List<Piece>();
        foreach (var piece in pieces)
            if (piece.Text is { } text && found.Count > 0 && found[^1].Text is { } before) found[^1] = new Piece(before + text, null);
            else if (piece.Text != "") found.Add(piece);
        return found;
    }

    /// <summary>Whether a local's value starts a path or an address of its own, rather than being a base.</summary>
    static bool Leads(Piece[] bound) => bound switch
    {
        [{ Var: not null }, ..] => bound.Length > 1,
        [{ Text: { } text }, ..] => text.StartsWith('/'),
        _ => false,
    };

    /// <summary>Null for an address that cannot be read. A path of its own is joined to the base of the client.</summary>
    public static Stated? Read(Piece[] template, ClientBase? client)
    {
        var read = Read(template);
        return read is { Base: null, Host: null, Parameter: null } && client is not null
            ? read with { Base = client.Name, Host = client.Value?.Host, Holds = client.Value }
            : read;
    }

    static Stated? Read(Piece[] template)
    {
        var pieces = Joined(template);
        string? @base = null, host = null;
        BaseValue? holds = null;
        // Each round replaces a leading local with its value, which cannot refer to itself.
        while (pieces is [{ Var: { } variable }, ..])
        {
            var alone = pieces.Count == 1;
            if (variable.Bound is { } bound && (alone || Leads(bound)))
            {
                pieces = Joined(bound.Concat(pieces.Skip(1)));
                continue;
            }

            if (alone) return variable.Parameter is { } parameter ? new Stated(null, null, template, parameter) : null;
            @base = variable.Base;
            holds = variable.Holds;
            pieces.RemoveAt(0);
            break;
        }

        if (pieces is [{ Text: { } start }, ..] && start.IndexOf("://", StringComparison.Ordinal) is var scheme and >= 0 && !start[..scheme].Contains('/'))
        {
            var rest = start[(scheme + 3)..];
            if (rest == "")
            {
                if (pieces.Count > 1 && pieces[1].Var is { } authority)
                {
                    @base = authority.Base;
                    holds = authority.Holds;
                    pieces.RemoveRange(0, 2);
                }
            }
            else
            {
                var end = rest.IndexOf('/') is var slash and >= 0 ? slash : rest.Length;
                host = rest[..end];
                holds = new BaseValue([], host);
                pieces[0] = new Piece(end == rest.Length ? "/" : rest[end..], null);
            }
        }

        // A variable right after the base is the path itself.
        while (@base is not null && pieces is [{ Var: { } variable }, ..])
        {
            if (variable.Parameter is { } parameter) return new Stated(null, null, template, parameter);
            if (variable.Bound is not { } bound) return null;
            pieces = Joined(bound.Concat(pieces.Skip(1)));
        }

        return new Stated(@base, host, pieces.ToArray(), null, holds);
    }

    /// <summary>The template with the text that a caller passes in place of the parameter.</summary>
    public static Piece[] Passed(Piece[] template, int parameter, Piece[] given) =>
        template.SelectMany(piece => piece.Var switch
        {
            { Parameter: { } own } when own == parameter => given,
            { Bound: { } bound } variable => [new Piece(null, variable with { Bound = Passed(bound, parameter, given) })],
            _ => [piece],
        }).ToArray();

    /// <summary>The path as an address writes it, in the form that `address` of a `[[need]]` entry states.</summary>
    public static (string? Path, string? Reason) Path(Piece[] template, string form)
    {
        var text = new StringBuilder();
        foreach (var piece in template)
            if (piece.Text is { } part) text.Append(part);
            else text.Append('{').Append(piece.Var!.Name).Append('}');
        var written = text.ToString();
        switch (form)
        {
            case "glob":
                if (written.StartsWith("**", StringComparison.Ordinal)) written = written[2..];
                written = WithoutQuery(written);
                var fixedParts = WithoutQuery(string.Concat(template.Select(piece => piece.Text)));
                if (fixedParts.StartsWith("**", StringComparison.Ordinal)) fixedParts = fixedParts[2..];
                if (fixedParts.IndexOfAny(['*', '[', '{']) >= 0) return (null, "the glob names no plain path");
                break;
            case "regex":
                if (template.Any(piece => piece.Var is not null) || !Regex.IsMatch(written, @"^/[A-Za-z0-9/\-_.~%]*$"))
                    return (null, "the pattern is no plain path");
                break;
            default:
                written = WithoutQuery(written);
                break;
        }

        if (template.All(piece => piece.Text is null) || written.Any(char.IsWhiteSpace)) return (null, "the argument is no path");
        return (written.StartsWith('/') ? written : "/" + written, null);
    }

    static string WithoutQuery(string path) => path.Split('?', '#')[0];
}
