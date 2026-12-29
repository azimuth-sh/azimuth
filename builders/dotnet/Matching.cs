using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Azimuth.Graph.DotNet;

/// <summary>Whether a type meets the keys of a kind's `match` that read code.</summary>
sealed class Matching(Repository repository, List<CodeFile> files, StartUp startUp)
{
    readonly Dictionary<string, HashSet<string>> entities = [];

    /// <param name="argument">The type argument of the implemented interface, for `{T}` and `reached_with`.</param>
    public bool Code(Kind kind, DeclaredType declared, List<(CodeFile File, SyntaxNode Node)> parts, out ITypeSymbol? typeArgument)
    {
        var type = declared.Symbol;
        typeArgument = null;
        ITypeSymbol? implemented = null;
        foreach (var (key, value) in kind.Match)
        {
            var names = Toml.Strings(value);
            var holds = key switch
            {
                "path" => true,
                "any_type" => value is true,
                "implements" => (implemented = type.AllInterfaces.FirstOrDefault(face => names.Contains(Symbols.FullName(face)))?.TypeArguments.FirstOrDefault()) is not null
                    || type.AllInterfaces.Any(face => names.Contains(Symbols.FullName(face))),
                "nested_implements" => Symbols.AllNested(type).Any(nested => nested.AllInterfaces.Any(face => names.Contains(Symbols.FullName(face)))),
                "derives_from" => Symbols.Bases(type).Any(each => names.Contains(Symbols.FullName(each))),
                "method_attribute" => Symbols.AllNested(type).Prepend(type).SelectMany(each => each.GetMembers().OfType<IMethodSymbol>())
                    .SelectMany(method => method.GetAttributes())
                    .Any(attribute => attribute.AttributeClass is { } used && Symbols.IsOrDerivesFrom(used, names)),
                "dbset_of" => names.Any(context => Entities(context).Contains(Symbols.Key(type))),
                "run_by_start_up" => value is true && startUp.Runs(type),
                "bound_as_options" => value is true && startUp.BindsAsOptions(type),
                "under_suite_path" => value is true && parts.Any(part => repository.SuitePaths.Any(suite => Repository.IsUnder(part.File.Path, suite))),
                _ => false,
            };
            if (!holds) return false;
        }

        typeArgument = implemented
            ?? (kind.Match.ContainsKey("implements") ? null : type.AllInterfaces.FirstOrDefault(face => face.TypeArguments.Length > 0)?.TypeArguments[0]);
        return true;
    }

    /// <summary>The types that a `DbSet` of the context holds.</summary>
    HashSet<string> Entities(string context)
    {
        if (entities.TryGetValue(context, out var known)) return known;
        var found = entities[context] = [];
        foreach (var file in files)
            foreach (var declaration in file.Tree.GetRoot().DescendantNodes().OfType<TypeDeclarationSyntax>())
            {
                if (file.Model.GetDeclaredSymbol(declaration) is not INamedTypeSymbol symbol || Symbols.FullName(symbol) != context) continue;
                foreach (var property in Symbols.Bases(symbol).Prepend(symbol).SelectMany(each => each.GetMembers().OfType<IPropertySymbol>()))
                    if (property.Type is INamedTypeSymbol { TypeArguments: [INamedTypeSymbol entity] } set
                        && Symbols.FullName(set) == "Microsoft.EntityFrameworkCore.DbSet<>")
                        found.Add(Symbols.Key(entity));
            }

        return found;
    }
}
