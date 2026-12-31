# alpha.14, the TypeScript graph builder: behaviors

A row is of one of two kinds. A row of behavior is one observable fact, and a test shows it. A row of prose says what a text tells its reader; its section begins with the words "Rows of prose", and no test reads the words of the text for it. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built and has no row. This list covers step 42 of the alpha.14 build order. The step also changes where the core starts every graph builder, so two rows of `alpha-14-structure.md` are replaced. Before the step, one section lists the field names and values that this list proposes. The section of the step has three tables: the behaviors the step adds or changes, the older rows that the changed ones replace, and the older rows that the step removes. A table with no rows is left out. The tests of the builder run behind the `playwright` feature, over a Next.js sample, through the core or through the builder's own command; tests of the builder's package alone under `node --test` show no row, because the coverage test reads only the Rust tests.

Status of this list: draft, revised by the maintainer's answers of 2026-12-31, not read.

## Field names and values this list proposes

The design names some of these, and a row marked "design" repeats it; a row marked "accepted" was decided by the maintainer on 2026-12-31. Each row marked "proposed" is a proposal for the maintainer to accept. `graph-1` is defined in `alpha-14-structure.md`, and the additions `tests`, `unread` and `needs[].finder` and the hole `{name}` or `{}` are proposed in `graph-builder-dotnet.md`. The TypeScript builder writes them the same way, and it writes no `references[].in_property` and no `reached_with`, because it refuses `follow` and `reached_with`.

| Field or value | Holds |
| --- | --- |
| the package (proposed) | `@azimuth-sh/graph-typescript` in `builders/typescript`, with one command, `azimuth-graph-typescript`. It depends on one exact version of the `typescript` package and on nothing else |
| the `command` under `[builder]` (design) | `npx --no @azimuth-sh/graph-typescript`. The core starts it in the folder of the first mount of its area, such as `website/`, so npx finds the version that `website/package.json` pins |
| the folder where the core starts every graph builder (design; the case of no mount proposed) | the first mount of the area in the order of `mounts` in `repository.toml`; for a mount that is a single file, the folder that holds it; for `mounts = ["."]`, the root. An area with a `profile` and `mounts = []` starts its builder at the root. This holds for the .NET and Rust builders and for the run of structure lint with planted cases too |
| the paths that the core passes (design) | `--root` as today, and `--profile`, `--project-file` and `--cache` as absolute paths. Every builder still reads the paths inside a structure profile from `--root`, never from its working folder |
| `builder` (proposed) | `name` is `azimuth-graph-typescript`, `version` is the version of the package |
| the options (proposed) | `--root`, `--profile` (repeated), `--project-file`, `--cache`, `--area` and `--version`, which prints the version and nothing else |
| the cache (accepted 2026-12-31) | none in alpha.14. The builder accepts `--cache`, writes nothing into that folder, and every pass is a full pass |
| what the builder reads (proposed) | the files ending in `.ts`, `.tsx`, `.mts`, `.cts`, `.js`, `.jsx`, `.mjs` and `.cjs` under the mounts of its area, also files that git does not track yet, and no file under `node_modules` or that `exclude` matches. It resolves imports with the `paths` of the `tsconfig.json` nearest above `app`, or, with no `app`, nearest above the first mount |
| an unreadable file (proposed) | a file with a syntax error, with the first error and its line as `reason` |
| `{file}` in `unit_name` (proposed) | the path of the file from the root of the repository, without its extension |
| the name of a unit of a kind with `units = "exports"` (proposed) | the name that `unit_name` gives, then `#` and the exported name, such as `website/lib/api#fetchPayout` |
| an offer of a page or a route handler (the rule design, the cases proposed) | the route from the file's folder under `app`, as Next.js resolves it: a route group `(name)` and a slot `@name` leave no segment, `[id]` is `{id}`, and `[...slug]` is `{slug...}` as the last segment. An optional catch-all `[[...slug]]` is unread. A page offers `GET`, and a route handler offers each method that it exports, such as `GET` and `POST` |
| `[[fact]]` (accepted 2026-12-31; the value forms proposed) | read with `call` selections only, by `receiver` (written `<package>:<Name>`), `receiver_not` and `method`, where a call of a function that no object carries, such as `fetch`, has no receiver and its name as `method`. The value forms `callee_name`, `callee`, `argument_form:<n>`, `argument_text:<n>` and `{ first_of = [...] }` are read. A row names the unit and the file of the call |
| what the builder does not read in alpha.14 (proposed) | the selections `creation` and `declaration`, the value form `type_argument:<n>`, and `[[resource]]`. Each is refused as a reading error with the message `` `<key>` in `<table>` is not read by this version of the TypeScript graph builder ``, so a `Resource:` line never silently finds nothing. No design sentence covers it, so it has no row |
| the hole of a template literal (proposed) | `{name}` where one variable fills the hole, and `{}` otherwise, as the .NET builder writes it |
| `tests` (proposed) | one entry for each call of a function that `[[builder.test_call]]` names, with the fields that `graph-builder-dotnet.md` proposes. `first_line` is the line of the first comment directly above the call, or of the call. A call through a member that `groups` names, such as `test.describe`, groups tests and is no test |
| the message of a refused key (proposed) | `` unknown key `<key>` in `<table>`. The TypeScript graph builder reads <the keys> `` |
| the release (design) | `@azimuth-sh/graph-typescript` is packed with the release's version and staged at npm in step 1, beside `@azimuth-sh/playwright`, by a job of its own. A person makes its first publication at npm |

## Step 42. The TypeScript graph builder

| Behavior | Quote from the design |
| --- | --- |
| `azimuth structure units` over the Next.js sample starts the TypeScript builder that `[builder]` names and lists the units of `website` | The TypeScript builder is the npm package `@azimuth-sh/graph-typescript`, a development dependency. |
| A profile with `command = "npx --no @azimuth-sh/graph-typescript"` under `[builder]` starts the builder that `website/package.json` pins | Its command is `npx --no @azimuth-sh/graph-typescript`. |
| The core starts a graph builder in the folder of the first mount of its area, such as `website/` | **The core starts a graph builder in the folder of its area, with no shell.** |
| Of two mounts, the builder starts in the folder of the first that `mounts` lists | The folder is the first mount of the area, in the order of `mounts` in `repository.toml`. |
| An area that mounts `.` starts its builder at the root of the repository | The folder is the first mount of the area, in the order of `mounts` in `repository.toml`. |
| An area whose first mount is a single file starts its builder in the folder that holds the file | For a mount that is a single file, the folder is the one that holds the file. |
| `npx --no @azimuth-sh/graph-typescript` in `website/` runs the version that `website/package.json` pins, with no `package.json` at the root | A builder starts there for the reason that an adapter starts in its suite's folder: each stack finds its own pin. |
| The .NET builder of an area that mounts a folder below the root still finds the tool that `.config/dotnet-tools.json` at the root pins | A builder starts there for the reason that an adapter starts in its suite's folder: each stack finds its own pin. |
| The core passes `--profile` and the `--profile` of each concern file as absolute paths | The paths of `--profile`, `--project-file` and `--cache` are absolute, because the builder starts in the folder of its area. |
| The core passes `--project-file` as an absolute path | The paths of `--profile`, `--project-file` and `--cache` are absolute, because the builder starts in the folder of its area. |
| The core passes `--cache` as the absolute path of `.azimuth/graph/<area>/` of the worktree | The paths of `--profile`, `--project-file` and `--cache` are absolute, because the builder starts in the folder of its area. |
| A builder started in the folder of its area still reads `solution`, `app` and every `path` of its profile from the root of the repository | **Every path in a structure profile starts at the root of the repository,** |
| Structure lint starts the builder for its planted cases in the folder of the area too | **The core starts a graph builder in the folder of its area, with no shell.** |
| The builder accepts `--cache`, writes nothing into that folder, and reads every file on every pass | A builder with no cache also takes a full pass. |
| The builder's document names its format, `graph-1`, and the builder `azimuth-graph-typescript` with its version | The document names its format, `graph-1`. |
| The .NET builder reads `api` and the TypeScript builder reads `website`, each with its own structure profile | **Each code tree has one structure profile and one graph builder.** |
| A file that two kinds match is a unit of the kind that is declared first | **The first kind that matches decides, in declared order.** |
| A file is a unit of a kind only when it meets every key of the kind's `match` | which code is a unit of the kind, see the next table; all its keys must hold |
| The builder matches `path` against the path from the root of the repository | **Every path in a structure profile starts at the root of the repository,** |
| With `directive = "use client"` a kind matches the files that start with that directive | TypeScript: by directive, such as `"use client"` |
| With `only_function_exports = true` a kind matches a module that exports only functions | TypeScript: `true` for a module that exports only functions |
| With `no_jsx = true` a kind matches a module that draws no element | TypeScript: `true` for a module that draws no element |
| A kind with no `units` makes one unit of each file | TypeScript: `"file"` for one unit per file, or `"exports"` for one unit per exported function |
| A kind with `units = "exports"` makes one unit of each exported function of a file | TypeScript: `"file"` for one unit per file, or `"exports"` for one unit per exported function |
| The builder names under `unclaimed` a file of its area that no kind claims | **The graph builder names the files that no kind claims, among the files it reads.** |
| A file that `exclude` matches is neither a unit nor unclaimed | TypeScript: globs of files that the graph builder leaves out |
| An import of a function of another file and its call give a reference with the member that is called | references between units, with the member used |
| A file with a syntax error is listed under `unreadable` with the reason | **The builder returns facts of exactly the files as they are now.** |
| A kind with `side = "browser"` publishes the side `browser` of `website` | **A kind may declare `side`.** |
| A need in a unit of a kind with `side = "browser"` has the side `browser` at its from end | A link end takes the side of the unit it comes from. |
| A `[[builder.convention]]` with `in = "folder"` makes `layout.tsx` referenced by the pages of its folder | TypeScript: a file convention, with `from` and `to`, which name kinds, and `in`, which is `folder` or `folder-and-above` |
| A `[[builder.convention]]` with `in = "folder-and-above"` makes `layout.tsx` referenced by the pages of its folder and of the folders below it | A structure profile declares the file conventions of a framework as references. |
| A page under `app` of a kind with `serves = "page"` offers `GET` and the route of its folder | TypeScript: `"page"`, `"route-handler"` or `"metadata-route"`, for units that offer routes |
| The builder reads the route of a page from its folder under `app` as Next.js resolves it | **The TypeScript graph builder reads the routes of a Next.js `app` folder as Next.js resolves them.** |
| A route group folder `(admin)` adds no segment, so `website/app/(admin)/payouts/[id]/page.tsx` offers `GET /payouts/{id}` | `website/app/(admin)/payouts/[id]/page.tsx` offers `GET /payouts/{id}`, because a folder in parentheses adds no segment and `[id]` is a parameter. |
| A folder `[id]` is the parameter `{id}` of the route | because a folder in parentheses adds no segment and `[id]` is a parameter. |
| A slot folder `@modal` adds no segment | **The TypeScript graph builder reads the routes of a Next.js `app` folder as Next.js resolves them.** |
| A catch-all folder `[...slug]` is the last segment `{slug...}` | **The TypeScript graph builder reads the routes of a Next.js `app` folder as Next.js resolves them.** |
| A page under an optional catch-all folder `[[...slug]]` is unread | **The TypeScript graph builder reads the routes of a Next.js `app` folder as Next.js resolves them.** |
| A route handler of a kind with `serves = "route-handler"` offers each method that it exports | TypeScript: `"page"`, `"route-handler"` or `"metadata-route"`, for units that offer routes |
| A file that `[[builder.metadata_route]]` names offers the route that the entry gives | TypeScript: a file and the route that it serves, with `file` and `route` |
| A unit of a kind with no `serves` offers no route | default: the units offer no route |
| `app` names the folder whose pages and route handlers the builder reads | TypeScript: the folder of the application's pages and route handlers |
| A profile of the TypeScript builder in an area of a component without `app` is a reading error | required by the TypeScript graph builder in an area of a component; a reading error in a library area |
| `app` in a profile of a library area is a reading error | **A TypeScript library area has no `app`.** |
| In a library area the builder reports no pages and no route handlers | In a library area it finds no pages and no route handlers, and `app` there is a reading error. |
| With `[builder.language_pages]`, a page under its `folder` offers its route under each of `prefixes` | TypeScript: the pages served under language prefixes, with `folder`, `prefixes` and `unprefixed_only` |
| `prefixes` defaults to the one empty prefix | in the table `folder` is required, `prefixes` defaults to `[""]` and `unprefixed_only` to none |
| A page under a segment that `unprefixed_only` names offers its route with no prefix only | in the table `folder` is required, `prefixes` defaults to `[""]` and `unprefixed_only` to none |
| A `[[builder.language_rewrite]]` serves a folder's pages under its `public_prefix` | TypeScript: a folder that is served under another public address, with `segment` and `public_prefix` |
| A call of `fetch` under a `[[need]]` with `function = "fetch"` gives a need of the entry's `component` | the name of the called function, such as `"fetch"` |
| A call on a value of the type `Page` that `@playwright/test` exports matches `receiver = "playwright-core:Page"` | TypeScript writes `<package>:<Name>`, such as `"playwright-core:Page"` |
| A `[[need]]` with `methods = ["goto"]` picks out only the calls of `goto` on its receiver | the methods of `receiver` that the entry picks out |
| `page.goto("/payouts")` in a test of `website` gives the need `website: GET /payouts` | **A test's stated landing address is a need, like a page it opens.** |
| With `options_argument = 1`, `fetch(url, { method: "POST" })` gives a need with POST | TypeScript: the position of the options that name the method |
| A call with no options gives a need with the entry's `verb`, or with GET | default: no options, and the method is `verb` or GET |
| A call whose options are spread into it is unread | default: `false`, and such a call is unread |
| With `spread_has_no_method = true`, such a call gives a need with the entry's `verb`, or with GET | TypeScript: `true` when options that are spread into the call never name a method |
| A template literal that starts with the variable that `base` names gives the path after it | the base that the path is joined to |
| Each `${...}` hole of a template literal after the base is a hole of the address, `{id}` where the variable `id` fills it and `{}` otherwise | **A need writes a hole as `{name}` where one variable fills it, and as `{}` otherwise.** |
| A need with a hole does not meet a route whose segment has other fixed text | **A segment with a hole keeps its fixed text when routes are matched.** |
| A call of a function whose name starts with `post` gives a need with POST | **A call names its method when the name of the called function starts with it as a word.** |
| A helper of a test that hands its path parameter to `page.goto` gives the need of the path that the test passes | **The builder reads a helper whose path parameter goes straight into the call.** |
| A call of `page.goto` inside a loop is unread | **A call inside a loop is unread.** |
| Where two `[[need]]` entries pick out one call, the first declared one decides | **The first entry that matches a call decides.** |
| A `[[need]]` with `from_side = "browser"` picks out only the calls in units of that side | the entry picks out only calls in units of this side, such as `"browser"` |
| A landing call with `address = "glob"` gives the path without a leading `**`, the query and the fragment | the path, without a leading `**`, the query and the fragment |
| A call whose argument names only a part of a path gives no need and is unread | **A form that names only part of a path gives no need, and the call stays unread.** |
| A call that no entry picks out gives no need, also a call of a test library | **The builder knows no test library by name.** |
| A `[[fact]]` with a `call` selection by `method = ["fetch"]` gives one row for each call of `fetch` in the area | calls, by `receiver`, `receiver_not` and `method` |
| A `call` selection by `receiver` picks out only the calls on a value of that type, written `<package>:<Name>` | calls, by `receiver`, `receiver_not` and `method` |
| A column with `callee_name` holds the name of the called function | the name of the called method |
| A column with `argument_text:0` holds the text of the first argument where the builder can read it | the text of argument `n`, where the graph builder can read it |
| A rule over that fact that allows `fetch` only in `website/lib/api.ts` reports a second module that calls `fetch` | A rule of the payouts `website` that only one client module calls `fetch` guards the finder of `website` in the same way. |
| While that rule passes, a `[[need]]` of `website` that it guards narrows | **A need finder narrows only while the rules that guard it hold.** |
| A .NET selection such as `argument` or `statements`, or a .NET value form such as `member_name`, in a `[[fact]]` of the TypeScript profile is refused as a reading error | **A graph builder also refuses a key, a selection or a value form that the tables mark for another language.** |
| A need names under `finder` the `[[need]]` entry that picked out its call | every unit of the far component counts for every Check whose tests use that finder |
| A need of `website (server)` for `GET /api/payouts/{id}` meets the offer of the .NET slice `Payouts/GetPayout` | A project with several code trees has several graph builders, and links join their graphs. |
| An edit of `Payouts/GetPayout.cs` owes the Checks whose browser tests open the page that calls it | Planning follows the link, so an edit of `Payouts/GetPayout.cs` owes the Checks whose browser tests open that page. |
| The page that calls the slice is not in the owned code of a Requirement whose root is the slice | Owned code does not follow the link, so the page is not a referrer of the slice |
| A rule of the TypeScript profile never reads a unit of the .NET builder | A rule runs only against the document of its own builder. |
| A call of `test` that `[[builder.test_call]]` names is an entry of `tests` with its unit, its file and its lines | TypeScript: the function that declares a test, with `function`, `from`, which is its package, and `groups`, which are its members that group tests |
| A call of a member that `groups` names, such as `describe`, is no entry of `tests` | TypeScript: the function that declares a test, with `function`, `from`, which is its package, and `groups`, which are its members that group tests |
| The needs of a test's own calls, also through functions of its own file, stand in its entry of `tests` | what each test calls |
| A marker in the comment above a test belongs to that test | A marker belongs to the test whose lines in the graph hold it, from its first attribute or doc comment to its end. |
| A key of the TypeScript builder's tables that it does not read is a reading error, with status 2 | **An unknown key is a reading error.** |
| A key that the tables mark for another language, such as `solution` or `fn_attribute`, is refused as a reading error | **A graph builder also refuses a key, a selection or a value form that the tables mark for another language.** |
| A `follow` or `reached_with` on a kind of the TypeScript profile is refused as a reading error | **A graph builder also refuses a key, a selection or a value form that the tables mark for another language.** |
| A call that a `[[need]]` without `component` picks out is unread, because the TypeScript builder reads no wiring | **A call whose component neither its entry nor the wiring gives is unread.** |
| Without the package installed, `azimuth structure units` names the structure profile and the missing program, and ends with status 2 | A missing builder is a named state: the command says which program is missing and how to install it. |
| A need in a unit of a kind with `side = "browser"` in a TypeScript library area, reached by a component that does not declare `browser`, is the finding `a-library-link-end-has-a-declared-side` | **Structure lint reports a `link` row of a need in a library area whose `from_component` does not declare its `from_side`.** |
| The release workflow packs `@azimuth-sh/graph-typescript` with the release's version and stages it at npm in step 1 | `@azimuth-sh/graph-typescript` is packed with the release's version and staged at npm in step 1, beside `@azimuth-sh/playwright`. |
| It is staged with `latest` and awaits its own approval at npm | Every npm package is staged in step 1 with `latest` and awaits its own approval at npm. |
| The package names its license, the project's site and the source repository, and carries a short readme | **The same release path packs and stages the TypeScript graph builder.** |
| The package is staged by a job of its own, so a run of the failed jobs stages it alone | At npm each package is staged by a job of its own |
| A person makes the first publication of the package at npm before trusted publishing is bound to it | A person makes its first publication at npm before trusted publishing is bound to it. |


| Replaces | In |
| --- | --- |
| The builder is started with the root of the repository as its working folder | `alpha-14-structure.md` |
