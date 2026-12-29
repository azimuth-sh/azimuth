# alpha.14, the .NET graph builder: behaviors

A row is of one of two kinds. A row of behavior is one observable fact, and a test shows it. A row of prose says what a text tells its reader; its section begins with the words "Rows of prose", and no test reads the words of the text for it. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built and has no row. This list covers steps 21 to 26 of the alpha.14 build order, one section for each step. Before the steps, one section lists the field names and values that this list proposes. Each section of a step has three tables: the behaviors the step adds or changes, the older rows that the changed ones replace, and the older rows that the step removes. A table with no rows is left out. A row that is replaced or removed stands in its older list no longer. The tests of the builder run behind the `dotnet` feature.

Status of this list: a draft, not read yet.

## Field names and values this list proposes

The design leaves these to the step that builds them. Each is a proposal for the maintainer to accept. `graph-1` is defined in `alpha-14-structure.md`, and this list only adds to it.

**Additions to `graph-1`:**

| Field | Holds |
| --- | --- |
| `unread` (proposed) | each call that a `[[need]]`, `[[resource]]` or offer finder picked out and could not read: `unit`, `finder` (the `name` of the `[[need]]` entry, absent for another finder), `file`, `line`, `reason`. `structure-facts-1` prints it with `area`, and the core adds it to the lists that it reads |
| `references[].in_property` (proposed) | the property that holds the reference, only where the kind of the `from` unit declares `follow` |
| `facts.resource` (proposed) | one row for each edge, with `unit`, `file`, `line` and `columns` `kind`, `name` and `edge`. The core adds the columns `area` and `unit`. The `name` of a setting is written with the first separator of its finder |
| `facts.package` | rows with no `unit`, `file` the project file, `columns` `project` (the project's name, such as `Payouts.Api.Tests`) and `package` |
| a hole in an `address` (proposed) | `{}` in place of the part that the code fills, as in `api: GET /api/payouts/export-{}.csv` |
| `builder` | `name` is `azimuth-graph-dotnet`, `version` is the version of the package |

**The builder's options.** It takes `--root`, `--profile` (repeated), `--project-file` and `--cache`, and `--version`, which prints the version and nothing else (proposed).

**What the builder reads** (proposed): the `.cs` files of the projects of the solution, also files that git does not track yet, and no file under `bin` or `obj`. A file with a syntax error is `unreadable`, and the `reason` is the first error with its line. A project that was not restored is a failure of the builder, with a message that names the project and `dotnet restore`.

**The cache layout** (proposed), under `--cache`: `meta.json` (the format of the cache, the builder, the SDK and the digests of the project setup and of the profile's files), `compile.json`, `files.json` and `names.json`. A cache that cannot be read takes a full pass.

**The lines on standard error** (proposed): `full pass: <reason>`, or `warm pass: <n> of <m> files bound`, and `MSBuild ran` in a pass that evaluated a project.

**The message of a refused key** (proposed): `` unknown key `<key>` in `<table>`. The .NET graph builder reads <the keys> ``.

## Step 21. The .NET graph builder, cold pass

| Behavior | Quote from the design |
| --- | --- |
| `azimuth structure units` over the .NET sample starts `dotnet azimuth-graph-dotnet` and lists the unit `slice Payouts/ApprovePayout` with the role operation | With this kind the file `Payouts/ApprovePayout.cs` is the unit `slice Payouts/ApprovePayout`. |
| The .NET builder puts a file that two kinds match into the unit of the kind that is declared first | **The first kind that matches decides, in declared order.** |
| The .NET builder matches a kind by code, such as every class that implements `IPayoutRule` | Example of a match by code: every class that implements `IPayoutRule`. |
| A file is a unit of a kind for the .NET builder only when it meets every key of the kind's `match` | which code is a unit of the kind, see the next table; all its keys must hold |
| The .NET builder matches `path` against the path from the root of the repository | **Every path in a structure profile starts at the root of the repository,** |
| The .NET builder fills `unit_name` from the parts that `path` captures, and from `{file}`, `{type}` and `{T}` | the name of a unit, with `{file}`, `{type}`, `{T}`, `{module}` or a part that `path` captures |
| With `implements` the .NET builder matches the types that implement one of the named interfaces | .NET: by code, the types that implement one of these interfaces. |
| With `nested_implements` it matches the types that hold a nested type that implements one of them | .NET: by code, the types that hold a nested type that implements one of these interfaces |
| With `derives_from` it matches the types that derive from one of the named classes | .NET: by code, the types that derive from one of these classes |
| With `method_attribute` it matches the types with a method that carries one of the named attributes | .NET: by code, the types with a method that carries one of these attributes, such as `"Xunit.FactAttribute"` |
| With `dbset_of` it matches the types that a `DbSet` of one of the named contexts holds | .NET: by code, the types that a `DbSet` of one of these database contexts holds |
| With `any_type` it matches every type | .NET: `true` for every type |
| With `run_by_start_up` it matches the types that start-up runs | .NET: `true` for the types that start-up runs |
| With `bound_as_options` it matches the types that are bound to configuration as options | .NET: `true` for the types that are bound to configuration as options |
| With `under_suite_path` it matches the files under the path of a suite of the project file | .NET: `true` for the files under the path of a suite |
| A partial class in two files is one unit of the .NET builder with two entries in `files` | a partial class in two files is several files |
| Two classes of one file that two units claim are two units, each with its own `first_line` and `last_line` | one class in a file that holds several is a part of a file |
| The endpoint, the request and the handler nested in one operation are parts of one unit and no units of their own | They are parts of the unit `slice Payouts/ApprovePayout` and have no kind of their own. |
| The .NET builder reads the profile and its concern files as one profile, so a concern file's kind claims code | Each concern file of the profile gets its own `--profile` after it, in the order of `include`, and the builder reads them as one profile. |
| The .NET builder names under `unclaimed` a `.cs` file of the solution that no kind claims | **The graph builder names the files that no kind claims, among the files it reads.** |
| A `README.md` beside the code is not among the unclaimed files of the .NET builder | `Payouts/README.md` is none. |
| `azimuth structure facts` shows a reference from the slice to the approval policy with the member that the slice calls | the slice references the approval policy |
| A reference of the .NET builder that names a type only, such as a base type or a parameter type, has no `member` | Such a reference names the interface as a parameter type, a base type or a registration, and calls no member. |
| The .NET builder reports no reference to a type of a framework or a package | A reference to code outside the repository, such as a framework type, is a reference to no unit and is not counted. |
| The references from a test class of the sample name the units and members that its tests call | what each test calls |
| The top-level statements of `Program.cs` are in the start-up unit, and their references are reported from it | the start roots, where start-up begins |
| `azimuth structure facts` lists an implementation for a slice that implements `IEndpoint`, with its members | The graph builder reports each implementation with its members. |
| The members of an implementation are those of the interface that the class implements or overrides | They are the members of the interface that the implementation implements or overrides |
| A member of the interface whose own code calls an implemented member is also among them | and the members of the interface whose own code calls one of them |
| The .NET builder reports a class that derives from a base class as an implementation of it | A base class counts as an interface here. |
| A class that overrides no member of its base class and implements none is not listed as an implementation | An implementation with no such member is not listed. |
| A class with the members of an interface that it does not declare is no implementation | **A graph builder reports only the implementations that the code declares.** |
| With `reached_with = "T"` the unit of a handler holds under `reached_with` the unit of its type argument | the type argument of the implemented interface or trait, whose unit reaches this one |
| With `reached_with` an EF configuration unit names the unit of its entity | A .NET structure profile may make EF configurations shared units that are reached with their entity. |
| A call of `MapPost` in a slice gives an offer at the slice, with the method and the path, and the component of the area in front | The graph builder reads an offer at the call that registers a handler for an address. |
| A reference to a handler that such a call registers carries `registers` | and the reference to the handler is a registering reference |
| A call that adds the routes of another unit under a prefix, such as `MapGroup`, gives its offers with the prefix and registers that unit | **A call that adds the routes of another unit under a prefix registers that unit too.** |
| `azimuth structure facts` prints a row of a declared fact with the unit, the file, the line and its columns | The builder reports one row of `http_call`, with the unit, the file, the line, the method `GetAsync` |
| A call that no selection of a `[[fact]]` picks out gives no row | The builder does not record every call. |
| Code that any one selection of a `[[fact]]` picks out gives a row | code that any one of them picks out gives a row |
| A `call` selection picks calls by `receiver`, `receiver_not` and `method` | calls, by `receiver`, `receiver_not` and `method` |
| A `creation` selection picks the creations of an object of a type | creations of an object, by `type` |
| A `declaration` selection picks the types that declare one of the named interfaces | declarations of types, by `implements` |
| An `argument` selection picks arguments of a type | .NET: arguments of a type, by `type` |
| With `callee_outside_repository = true` an `argument` selection keeps only calls of code outside the repository | `callee_outside_repository = true` keeps only calls of code outside the repository |
| A `statements` selection gives every statement of the methods named `in_method`, in units of `in_role` | .NET: every statement of the methods named `in_method`, in units of the role `in_role` |
| A `members` selection gives the members of the named types that are nested in a unit of `nested_in_kind` | .NET: the members of the types named `of_type_named` that are nested in a unit of the kind `nested_in_kind` |
| A column `callee_name` holds the name of the called method | the name of the called method |
| A column `callee` holds the full name of the called method, or `new` and the created type | the full name of the called method, or `new` and the created type |
| A column `argument_form:<n>` holds `literal`, `interpolated`, `constant` or `none` | how argument `n` is written: `literal`, `interpolated`, `constant` or `none` |
| A column `argument_text:<n>` holds the text of the argument where the builder can read it | the text of argument `n`, where the graph builder can read it |
| A column `type_argument:<n>` holds a type argument, and `first` and `last` are read in place of `n` | type argument `n`; `first` and `last` are also read |
| A column `only_argument_type` holds the type of the argument of a call with one argument | .NET: the type of the argument of a call that has one argument |
| Columns `member_name` and `member_type` hold the name and the type of a member | .NET: the name and the type of a member |
| A column `type_name` holds the name of a declared type | .NET: the name of a declared type |
| Columns `container_kind` and `container_static` hold what a declared type is nested in and whether that is static | .NET: what a declared type is nested in, and whether that is static |
| A `first_of` column holds the first value form that gives a value | the first of several value forms that gives a value |
| A `call_on` column is `true` when a statement is a call on a name of the type and every column in `reads` was read | .NET: `true` when a statement is a call on a name of the type `T` and every column in `reads` was read |
| A `declared_at` column holds the file that declares the type of another column, or `outside` | .NET: the file that declares the type in another column, or `outside` |
| A rule that requires every class implementing `IEndpoint` to be nested in a static class reports one that is not | the .NET graph builder records whether a class that implements `IEndpoint` is nested in a static class, and a rule over that fact requires it |
| `azimuth structure facts` lists under `package` each package of each project of the solution | package of a project |
| A half-written `.cs` file is listed under `unreadable` with a reason, and the facts of the other files are still reported | Where it could not read some files, it returns those facts plus the files it could not read, with the reason. |
| After an edit of a file the next run reports the facts of the edited text | **The builder returns facts of exactly the files as they are now.** |
| With `follow = "used properties"` a reference from a DbSet member of the context to its entity carries the property | **A kind may count its members by use,** |
| A `[builder]` key that neither the core nor the .NET builder reads stops the command as a reading error, with status 2 | The graph builder that the structure profile names reports an unknown key that only it reads, and that is a reading error too. |
| A profile of the .NET builder without `solution` under `[builder]` is a reading error | required by the .NET graph builder |

## Step 22. The disk cache of the .NET builder

| Behavior | Quote from the design |
| --- | --- |
| After a first run the builder has written its cache into `.azimuth/graph/<area>/` | **The cache of a graph builder lives in the worktree, in `.azimuth/graph/<area>/`.** |
| A second worktree of the sample keeps its own cache, and its first pass is a cold pass | two worktrees of `payouts` each keep their own `.azimuth/graph/api/`, and the first pass in a new worktree is a cold pass |
| A second run with a cache is a warm pass | A pass that starts from the cache is a warm pass. |
| A run with no cache takes a full pass | A builder with no cache also takes a full pass. |
| After an edit inside a body a warm pass binds the edited file alone | an edit inside the handler of `ApprovePayout` binds `ApprovePayout.cs` again and takes every other file from the cache |
| After an edit of a declaration it also binds the files that mention a changed name | the edited file, and the files that mention a changed name |
| After a change of a base type it also binds the files that mention a member name of either base type | A change of a base type adds the member names of both base types |
| After a file is added it binds the new file and the files that mention its names | the new file, and the files that mention its names |
| An added file runs the project evaluation again and nothing else of MSBuild | Only the project evaluation runs again, for the list of files |
| After a file is deleted it binds the files that mention its names, and MSBuild does not run | the files that mention its names. MSBuild does not run |
| A change of a project file of the solution takes a full pass | a change of the project setup |
| A change of an implicit conversion takes a full pass | of an implicit conversion |
| A change of an operator takes a full pass | of an operator |
| A change of a global using takes a full pass | **Some changes take a full pass:** a change of the project setup, of an implicit conversion, of an operator or of a global using. |
| An edit of a kind's `match` changes the units of the next warm pass | Kinds are matched again on every pass. |
| A warm pass after each of these edits prints the same `graph-1` document as a cold pass over the same tree | **A warm pass is checked against a cold pass.** Both must give the same facts. |

## Step 23. Needs and landing addresses in the .NET builder

| Behavior | Quote from the design |
| --- | --- |
| A `GetAsync` call of `HttpClient` that a `[[need]]` entry picks out gives a need with the component, the method and the path | **The graph builder reads the method and the path from the call.** |
| An entry with `receiver` picks out calls on that type | the type that the call is made on |
| An entry with `function` picks out calls of that function | the name of the called function, such as `"fetch"` |
| An entry with `client`, such as `bank`, picks out calls on `factory.CreateClient("bank")` | an entry picks out `factory.CreateClient("bank")` by its client name |
| An entry with `base` picks out calls whose path is joined to that base, as in `new Uri(WebsiteUrl, "sitemap.xml")` | another picks out `new Uri(WebsiteUrl, "sitemap.xml")` by its base |
| An entry with `host` picks out calls to that host | the host of the address |
| With `methods` an entry picks out only those methods of the receiver | the methods of `receiver` that the entry picks out |
| With `from_side` an entry picks out only calls in units of that side | the entry picks out only calls in units of this side |
| A need carries the `kind` of its entry, and `route` where the entry declares none | It may declare `kind`, the link kind of its needs, and the default is route. |
| A call that names no method takes the `verb` of the entry | the method of a call that names none |
| A call that names no method, under an entry with no `verb`, gives no need | a call that does not is unread |
| With `route_argument` the path is read from the argument at that position | the position of the argument that holds the path, from 0 |
| With `verb_argument` the method is read from the argument at that position | the position of the argument that holds the method, from 0 |
| With `verb_call` the method is read from the named call in the same chain | the call in the same chain whose first argument holds the method |
| Where two entries match one call, the need has the component of the first declared one | **The first entry that matches a call decides.** |
| A call that no entry matches gives no need | A call that no entry matches is unread |
| A segment of an interpolated path that holds a hole keeps its fixed text in the need's address | A hole is a part of the path that the code fills at run time. |
| A need for `/api/payouts/export-{}.csv` does not meet the offer `GET /api/payouts/summary` | a call of `/api/payouts/export-${month}.csv` does not meet `GET /api/payouts/summary`, although a hole alone would stand for any segment |
| A helper whose path parameter goes straight into the call gives the need of the path that its caller passes | **The builder reads a helper whose path parameter goes straight into the call.** |
| A call inside a loop gives no need | **A call inside a loop is unread.** |
| A landing call of an entry gives a need, as a page that the test opens does | **A test's stated landing address is a need, like a page it opens.** |
| A click whose test states no landing address gives no need | **A click whose test states no landing address adds no need.** |
| With `address = "path"`, the default, the builder reads the argument as a path | the default: a path, as in any other call |
| With `address = "glob"` it reads the path without a leading `**`, the query and the fragment | the path, without a leading `**`, the query and the fragment |
| With `address = "regex"` it reads a pattern that is a plain path | the path, only when the pattern is a plain path. Otherwise the call is unread |
| A landing call whose pattern names only part of a path gives no need | **A form that names only part of a path gives no need, and the call stays unread.** |
| The builder reads a landing call of a test library only through a `[[need]]` entry of the profile | **The builder knows no test library by name.** |
| An assertion on the text of the page's address in the test's own code gives no need | **An assertion that takes the page's address and checks it in the test's own code is counted, not read.** |

## Step 24. The Aspire wiring reader

The examples use a `worker` that calls `api` through a client that joins each path to a base, and an AppHost that fills the setting of that base.

| Behavior | Quote from the design |
| --- | --- |
| A call that an entry picks out by its base, where the entry names no component, gets the component from the AppHost of the sample | The wiring reader reads the AppHost, so a call of `/api/payouts/{id}` with GET gives the need `api: GET /api/payouts/{id}`. |
| The component is that of the project whose address the AppHost puts into the setting that holds the base | The component that those calls reach comes from the wiring: the setting that holds the base and the code that starts the components and fills that setting. |
| An entry that names a component keeps it, also with an AppHost that fills the setting | the component that the calls reach |
| Where the AppHost is not in the solution, an entry's own component is the need's component | Where the wiring lies outside the repository, or no graph builder reads it, the entry names the component itself. |

## Step 25. Resource finders in the .NET builder

| Behavior | Quote from the design |
| --- | --- |
| A `[[resource]]` entry with `select` gives a row of `resource` for each call it picks out, with the name from `name` | It picks out code with the selections of `[[fact]]` and names the argument that holds the name. |
| A `[[resource]]` entry with `files` and `keys = "json"` gives a row for each key of the files, such as `appsettings.json` | Or it picks out files with `files` and reads their keys with `keys`. |
| `azimuth structure facts` prints each edge under `resource`, with `kind`, `name`, `area`, `unit` and `edge` | The builder reports each edge as a row of the built-in fact `resource`. |
| The `edge` of a row is the `edge` of its entry | `edge`, which is `defines` or `uses` |
| `GetValue("Payouts:Limits")` in a slice gives a `setting` that the slice uses | Other units use it, such as the code that reads it. |
| With `separators = [":", "__"]` the spellings `Payouts:Limits` and `Payouts__Limits` give rows with one name | So `Payouts:Limits` and `Payouts__Limits` are one setting. |
| A `ToTable("payouts")` call that an entry picks out gives a row that defines the table `payouts` | these entries of the payouts profile find the settings of `api` and the tables that its EF configurations map |
| A name that the builder cannot read gives no row | A name that the builder cannot read is unread, as for a route. |
| The `area` of a row is the area that the structure profile reads | The area of a resource is the area that the structure profile reads. |
| A rule over the fact `resource` judges the rows that the builder reports | `kind`, `name`, `area`, `unit` and `edge`, which is `defines` or `uses` |

## Step 26. The .NET builder in the release

| Behavior | Quote from the design |
| --- | --- |
| The builder packs as the dotnet tool `Azimuth.Graph.DotNet` with the command `azimuth-graph-dotnet` | The .NET builder is the dotnet tool `Azimuth.Graph.DotNet` with the command `azimuth-graph-dotnet` |
| The sample pins the packed tool in `.config/dotnet-tools.json`, and `azimuth structure units` starts it from there | pinned in `.config/dotnet-tools.json` |
| With the tool not restored, `azimuth structure units` names the structure profile with the message of dotnet and ends with status 2 | `dotnet azimuth-graph-dotnet` ends with a failure, and `azimuth structure units` names `azimuth/structure/api.toml` with the message of dotnet and ends with 2 |
| The release workflow packs the builder with the version of the release | The CLI and its adapters are released together under one version |
| The release workflow pushes the builder's package to NuGet after the approval, before the draft is published | Every NuGet package is pushed in step 3, before the draft is published. |
| The package names its license, the project's site and the source repository, and carries a readme | **A package says where it comes from.** |
