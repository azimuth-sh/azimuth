# alpha.14, planning with facts: behaviors

A row is of one of two kinds. A row of behavior is one observable fact, and a test shows it. A row of prose says what a text tells its reader; its section begins with the words "Rows of prose", and no test reads the words of the text for it. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built and has no row. This list covers steps 27 to 34 of the alpha.14 build order, one section for each step. Before the steps, one section lists the field names and values that this list proposes. Each section of a step has three tables: the behaviors the step adds or changes, the older rows that the changed ones replace, and the older rows that the step removes. A table with no rows is left out. A row that is replaced or removed stands in its older list no longer. The tests of steps 27 to 33 run the core over `graph-1` documents of the test graph builder. Those of step 34 also run behind the `dotnet` feature.

Status of this list: read and accepted by a person on 2026-12-30. On 2026-12-30 the person agreed to added rows for library areas.

## Field names and values this list proposes

The design names most of these, and a row marked "design" repeats it. The rest are left to the step that builds them, and each row marked "proposed" is a proposal for the maintainer to accept. `graph-1` is defined in `alpha-14-structure.md`, and `graph-builder-dotnet.md` adds `tests`, `unread`, `needs[].finder` and `references[].in_property` to it. This list only says how the core reads them.

| Field or value | Holds |
| --- | --- |
| the schema units (design) | the units of a kind of the role global that declares `schema = true`. All of them together are the schema of their component, and in a library area the schema of each component that reaches the library |
| the tests of a Check (design) | the entries of `graph-1` `tests` whose lines, from the first attribute or doc comment to the end, hold a marker of the Check. A marker that no entry holds counts for every entry of the unit that holds it |
| what a test unit references outside its tests (design) | belongs to every test of the unit, such as a class fixture |
| a suite that a graph builder reads (design) | a suite whose `path` holds at least one test of the graph |
| `unnarrowed, unread test` (design) | the reason of a Check with a marker that enrolls no test of the graph |
| the number of tests of a Check, for the floor (design) | counted in the graph |
| `owed_by` (design), in `check-1`, `status-2` and `requirement-2` | one entry for each reason, present only for a Check whose `reason` is `an input changed`. `reason` is the word of the design's table Why a Check is owed, `files` paths from the root, `units` entries of `area` and `name`, and on a `fallback` entry `would_owe_if_managed` |
| the parts of a suite that no builder reads (design) | `claim`, `files`, `environment` and `method`, with the scheme `parts-2` |
| the layout of `parts-2` (design) | one digest for each of `tests`, `operation`, `helpers`, `global`, `other` and `floor` in place of `files`. Every part is present, and only the floor Check has `floor`. A part with no file holds only its name line. The lines of the fingerprint stand in the order `claim`, `tests`, `operation`, `helpers`, `global`, `other`, `floor`, `environment`, `method` |
| the floor part (design) | the entries of the files that no Check of the suite has among its inputs, and the ids of the suite's Checks, sorted |
| `method` of a `result-1` body (design; the key `files` is proposed) | adds `providers`, each with `name`, `version` and `rust_analyzer` where the graph names it, and `profiles`, each with `area` and `files`, the object ids of the structure profile and of its concern files |
| the line when the builder of an area fails (proposed) | `the graph builder of area <area> failed: <message>`, on standard error |
| the order of a run (proposed) | the ids in the request of each launch and in `run-1` `suites[].checks` stand in the default order, and the suites launch in the order of their first Check |
| the records in `links/` (proposed) | one file for each host process, `links/<process id>-<random>.jsonl`, one JSON object on each line, with `test`, `kind` and `address` |
| `links` of `adapter-report-1` and of a `result-1` body (design) | entries of `test` and `links`, each link with `kind` and `address`. `test` is the name the adapter gives the test in `tests[].name`. A result holds the entries of the tests of its Check |
| `rule` in `structure-lint-1` (proposed) | `every-link-is-read-by-a-finder` for an unseen link, with the file and line of the test, and `a-harness-log-arrives` for a suite whose latest results hold no `links`, with `stops_merge` false |

## Step 27. The code part of each Check

| Behavior | Quote from the design |
| --- | --- |
| With a structure profile that manages the whole area, an edit of the slice `Payouts/RefundPayout`, which no test of a Check of `ApprovePayout` reaches, leaves that Check kept | The slice `Payouts/RefundPayout` does not join. |
| An edit of the slice that offers the route a test of the Check needs owes the Check | what the Check's tests reach by needs and direct references; |
| An edit of a unit that a test references directly owes the Check | what the Check's tests reach by needs and direct references; |
| A unit that a reached unit references joins the Check's inputs, such as the approval policy that the slice references | The slice `Payouts/ApprovePayout` and the approval policy that it references join the code part. |
| An edit of a global unit of a component that the suite starts owes every Check of the suite | **Global code and what it uses join every Check whose suite starts its component.** |
| An edit of a shared unit that a global unit references owes every Check of the suites that start the component | An edit of the helper owes every Check that starts `api`. |
| An edit of a test file of the Check owes it | the tests and their apparatus; |
| An edit of apparatus that a test of the Check reaches owes the Check | the tests and their apparatus; |
| Apparatus that a test class references outside its test methods, such as a class fixture, joins the Checks of the class's tests | What a test unit references outside its tests, such as a class fixture, belongs to every test of the unit. |
| An edit of an operation that apparatus references owes the Checks whose tests reach that apparatus | An edit of `CreatePayout` then owes the Checks whose tests use that builder. |
| An edit of a test file that holds no test of the Check, and that no test of the Check reaches, leaves the Check kept | an edit owes the Checks whose markers the test carries |
| An edit of a unit that a test of another Check reaches, and no test of this one, leaves this Check kept | It is the Check's code part, see The code part, plus the files that are not units, see Files that are not units. |
| A reference into another area puts the unit whose lines hold `to_line` into the code part, also where that area belongs to another component | The core reaches each unit of the other area whose lines in `to_file` hold `to_line`. |
| A Check of `worker-tests` whose code part holds the caller of `PayoutSchedule.Next` is owed after an edit of `PayoutSchedule` | A Check of `worker-tests` whose code part holds the caller holds `PayoutSchedule` too |
| A test's reference into another area, with `to_file` and `to_line`, reaches the unit there | the graph builder reports the place where that code is declared, with `to_file` and `to_line` in place of `to` |
| An edit of a file that a reached unit references and that lies in an area with no structure profile owes the Checks whose code part holds the unit | An edit of such a file also counts as an edit of the unit that references it. |
| An edit of a file that a reached unit references and whose area's builder failed owes the Checks whose code part holds the unit | An edit of such a file also counts as an edit of the unit that references it. |
| An edit of a file that a reached unit references and that its builder lists under `unreadable` owes the Checks whose code part holds the unit | An edit of such a file also counts as an edit of the unit that references it. |
| A call of an interface member puts every implementation that lists the member into the code part | **For reach, a call through an interface counts as a reference to each implementation of the called member.** |
| An implementation that does not list the called member stays out of the code part | **A call reaches only the implementations that list the called member.** |
| A reference that names only an interface puts no implementation into the code part | **A reference that names only an interface reaches no implementation.** |
| A call of an interface puts into the code part an implementation that names its `interface_file` and `interface_line` in another area | The core counts the implementation for each unit of the other area whose lines in `interface_file` hold `interface_line`. |
| An implementation in `worker` of an interface of `Payouts.Domain` is an input also of a Check of `api` that reaches the caller | That holds also for a Check of `api`, which never runs `NightlyCutoffRule`, so it errs toward owing more. |
| Global code that calls a member of a discovery interface does not bring the slices into every Check | **The core does not follow the implementations of a discovery interface.** |
| An edit of a slice that global code reaches only through a registering reference does not owe every Check that starts the service | **The closure from global code does not follow a reference that registers an offer.** |
| A router that global code adds under a prefix with a registering reference is not global code | **A call that adds the routes of another unit under a prefix registers that unit too.** |
| A test that calls the offer of a registered handler still has that handler in its Check's inputs | what the Check's tests reach by needs and direct references; |
| A Check whose code part holds an event's type holds the handler that names it under `reached_with` | so a Check whose code part holds `PayoutApproved` holds `NotifyFinance` |
| A Check that holds only the caller of the handler interface does not hold every handler | A Check that holds only `PayoutEvents` does not hold every handler. |
| A `reached_with` type argument of another area, written as a file and a line, brings the unit that names it into the Check of the unit at that place | A type argument of another area under `reached_with` is written the same way, as a file and a line. |
| A call of an interface of a code role puts no implementation of the role test or apparatus into the code part | **An interface of a code role reaches no implementation of the role test or apparatus.** |
| With a kind that counts members by use, a slice that names only the payouts member of the context has `Payout` among its inputs and not `PayoutLimit` | A slice that reads only payouts reaches the entity `Payout` and not the entity `PayoutLimit`. |
| Counting by use leaves structure lint's findings on such a reference as they were | Structure rules see every reference. |
| An edit of a unit of the schema, such as a new migration, owes every Check whose suite starts that component, also one whose tests reach no table | **The database schema is one unit: all migrations together.** |
| A setup joins a Check whose code part holds a unit that the setup references directly | an edit of code that joins through a setup, because the code part holds a unit that the setup or its start tasks use directly |
| An edit of a unit that a joined setup registers, and that the Check does not reach, leaves the Check kept | **A setup that joins a Check brings itself and its start tasks, and not the rest of what they use.** |
| A setup that references only global units of a Check's code part does not join it | an input of the Checks whose code part holds a unit that it or its start tasks use directly, other than global units |
| A registering reference of a setup counts as a use, so a setup that registers a handler joins the Check that holds the handler | **A registering reference still counts as a use for the role setup.** |
| Where one file holds several units, an edit of the file owes the Checks of each | an edit to the file counts as an edit to each of them |
| A partial class in two files owes its Checks after an edit of either file | a partial class in two files is several files |
| Of a suite that starts only `website`, an edit of the slice of `api` whose route a page calls owes no Check | **A suite joins only the components its `starts` names.** |
| An edit of a global unit of a component that the suite does not start owes none of its Checks | **A suite joins only the components its `starts` names.** |
| An edit of a file that is in no unit, in an area of a component that a suite starts, owes every Check of the suite | A file that is in no unit owes every Check of the suites that use its area. |
| An edit of such a file in the area that holds a suite owes every Check of the suite | A suite uses an area when the area builds a component that the suite starts, holds the suite, or is run by the suite's wiring. |
| An edit of such a file owes no Check of a suite that does not use its area | It is the Check's code part, see The code part, plus the files that are not units, see Files that are not units. |
| An edit of a unit of the role other owes every Check of the suites that use its area | an edit owes every Check of the suites that use its area |
| An edit of a file in an area with no structure profile owes every Check of the suites that use the area | **One rule covers the files that are not units of a code kind.** |
| An edit of a file in an area that no suite uses owes every Check of the repository | **An area that no suite uses owes every Check of its repository.** |
| An edit of a file of the area `model` changes no code part | **The area `model`, which holds the model files, owes no Check by the code part.** |
| An edit of a claim in a `verification.md` changes only the claim part of its Check | an edit of a claim in a `verification.md` changes the claim part of its Check and no code part |
| An edit of a file that a suite names under `loads` owes every Check of that suite | **An edit to a file a suite loads owes every Check of that suite, and nothing in the other suites.** |
| It owes no Check of a suite that does not name it, also of a suite that uses its area | **A file that a suite names under `loads` is owed through `loads` and not through its area:** |
| A file that two suites name under `loads` owes the Checks of both | **A file that several suites load stands in the `loads` of each of them.** |
| An edit of a file that matches a `[[reads]]` pattern owes the Checks whose tests reach the unit in `by` | **An edit to a file under the pattern counts as an edit to the unit that reads it.** |
| It owes no Check that does not reach that unit, although the Check's suite uses the file's area | Such a file is owed through its reader and not through its area. |
| With no `managed` folder, an edit of any unit of a code role owes every Check of the suites that use its area | **Units of a code role outside managed folders take the global fallback.** |
| An edit of a unit of a code role outside the managed folders owes every Check of the suites that use its area, also one whose tests do not reach it | **Planning follows the managed folders.** |
| An edit of a file in a managed folder that no kind claims owes every Check of the suites that use its area | it takes the global fallback until a kind claims it |
| An edit of a file that the builder lists under `unreadable` owes every Check of the suites that use its area | The core gives an unreadable file the global fallback. |
| An edit of a unit in a managed folder that no link or reference reaches and no suite loads owes no Check but the floor Check | A unit that no reference reaches and no suite loads owes only the floor. |
| When a test of a Check has a route that the builder could not read, an edit of any slice owes the Check | **A Check is not narrowed when the core cannot tell what its tests reach.** |
| So does a route that the builder could not read in apparatus that the test reaches | **A need with no offer, or an unread call, in code that a test reaches leaves the Check unnarrowed too.** |
| When a test of a Check needs a route that no unit offers, an edit of any slice owes the Check | when a test needs a route that no unit offers |
| A need on a component that the suite does not start, with no offer, leaves the Check narrowed | A need on another component reaches a stand-in. |
| When the builder of an area fails, every file of the area owes every Check of the suites that use it | When the builder fails, every file of its area takes the global fallback |
| Restoring the earlier content of a reached unit keeps the Check again | **Validity follows content, not commits.** |
| An edit of a setup that start-up calls owes only the Checks whose code part holds a unit that the setup uses directly | **The closure from global code stops at a unit of the role setup.** |
| An edit of a slice whose services only such a setup registers owes no Check that does not reach the slice | Without the stop, a setup that start-up calls would bring everything it registers into every Check. |
| A unit of the role setup that a setup references is a start task of that setup | **A start task is a unit of the role setup that another setup references.** |
| A Check whose code part holds a unit that a start task uses directly holds the start task and its setup | A setup that joins a Check brings itself and its start tasks |
| A marker on a test method puts only what that test reaches into the Check's code part | A marker belongs to the test whose lines in the graph hold it, from its first attribute or doc comment to its end. |
| A marker on a test class puts what every test of the class reaches into the Check's code part | It is valid on a test method, or on a test class, where it means all tests of the class. |
| A marker on a Rust test module puts what every test of the module reaches into the Check's code part | A marker that no test holds, such as one on a test class or on a Rust module, belongs to every test of the unit that holds it. |
| A kind of the role global with `schema = true` is read with no reading error | **A kind of the role global may declare `schema = true`.** |
| `schema = true` on a kind of another role is a reading error | `schema = true` on a kind of another role is a reading error. |
| A new migration owes no Check of a suite that does not start the component of the schema | **A suite that does not start the component of the schema owes it only through its code part or its `loads`.** |
| A new migration owes every Check of a suite that names the migrations under `loads` | A new migration owes its Checks only when the suite names the migrations under `loads`. |
| A Check with a marker in a file that the builder lists under `unreadable` is owed by every edit | **A Check is not narrowed either when one of its markers enrolls no test that the graph holds.** |
| The other Checks of that suite stay narrowed | The Checks marked in that file are owed by every edit, and the other Checks of the suite stay narrowed. |
| A suite whose graph holds a test under its `path` is narrowed among its Checks | **A graph builder reads a suite when its graph holds a test under the suite's `path`.** |
| A page that a browser test opens and that calls a route no unit offers leaves the Check unnarrowed | Every edit owes the Checks of that test. |
| A need on a component that another repository builds leaves the Check narrowed | **A need on a component that another repository builds reaches no unit, and the Check stays narrowed.** |
| An edit of a file in no area owes every Check of the repository | **A file in no area owes every Check of its repository,** |
| An edit of a file in no unit of an area with no structure profile that builds no component owes every Check of the repository, also when the area holds a suite | **Until a graph builder reports the areas that a suite's wiring runs, every suite uses an area that builds no component.** |
| An edit of a global unit of a library area owes every Check of a suite that starts a component that reaches the library | **Global code of a library area and what it uses join every Check whose suite starts a component that reaches the library.** |
| An edit of a unit that such a global unit uses owes the same Checks | **Global code of a library area and what it uses join every Check whose suite starts a component that reaches the library.** |
| It owes no Check of a suite that starts no component that reaches the library | An edit of `PayoutClock` owes every Check of `api-tests` and of `worker-tests`, and no Check of a suite that starts only `website`. |
| A new migration in a library area owes every Check of a suite that starts a component that reaches the library, also one whose tests reach no table | **The schema of a library area joins every Check whose suite starts a component that reaches the library.** |
| The schema units of a library area are the schema of each component that reaches the library | In a library area they are the database schema of each component that reaches the library. |
| A new migration in a library area that `worker` reaches owes every Check of `worker-tests`, with no `loads` entry | Unlike migrations in an area of `api`, which `worker-tests` owes only through `loads`, these join its Checks because `worker` reaches `data`. |
| An edit of a file in no unit of a library area owes every Check of a suite that starts a component that reaches the library | **A suite uses a library area when the area holds the suite, or when the suite starts a component that reaches the library.** |
| It owes every Check of the suite that the library area holds | **A suite uses a library area when the area holds the suite, or when the suite starts a component that reaches the library.** |
| It owes no Check of a suite that starts no such component and stands in another area | A suite that starts only `website` does not use `domain`, and the edit owes none of its Checks. |
| An edit of a unit of a code role outside the managed folders of a library area owes every Check of the suites that use the library area | **The global fallback makes a file or a unit an input of every Check of the suites that use its area.** |
| A component that reaches the library only through a second library area makes its suites use both | The references may pass through another library area. |
| When the builder of an area of a component fails, a suite that starts that component uses every library area | When the graph builder of an area of the component fails, the component reaches every library area. |
| An edit of a file in no unit of a library area that no component reaches and that holds no suite owes every Check of the repository | **An area that no suite uses owes every Check of its repository.** |
| An edit of a file in no unit of a library area owes no Check of a suite that uses only areas of components, although every suite uses an area with no structure profile that builds no component | This rule leaves out a library area, whose uses follow the components that reach it. |

## Step 28. Links in planning and guarded finders

| Behavior | Quote from the design |
| --- | --- |
| Planning follows a link from a page that a browser test opens to the unit that offers the route the page calls, so an edit of `Payouts/GetPayout` owes the Check | Planning follows the link, so an edit of `Payouts/GetPayout.cs` owes the Checks whose browser tests open that page. |
| A link does not join two units that share no address | **A link through an address joins a unit that calls a route and the unit that offers it; they share no code.** |
| A link of a published kind from `link_kinds` is followed as a route is | the core matches every kind by kind, component and address |
| A finder narrows while every rule in its `guarded_by` is enforced and passes on the current code | The finder narrows only while every named rule has an enforcer |
| While a rule in `guarded_by` has `level = "review"`, every unit of the far component counts for every Check whose tests use the finder | so it is not `level = "review"`, is not `level = "warn"`, and passes on the current code |
| While such a rule has `level = "warn"`, every unit of the far component counts for those Checks | so it is not `level = "review"`, is not `level = "warn"`, and passes on the current code |
| While such a rule is broken on the current code, such as by a test helper that opens a `Socket`, every unit of `api` counts for those Checks | A test helper that opens a `Socket` breaks the rule. |
| Once the code is fixed, those Checks narrow again | Until the code is fixed, every unit of `api` counts for the Checks whose tests use `tests-call-api`. |
| A finder that names two guards, one of them broken, does not narrow | While one does not, every unit of the far component counts for every Check whose tests use that finder |
| A Check whose tests use no unguarded finder stays narrowed while another finder is unguarded | every unit of the far component counts for every Check whose tests use that finder |
| A finder reached through a test helper counts as used by the test | because the unseen call may sit in a helper that many tests reach |
| A finder with no `guarded_by` never narrows | A finder with no `guarded_by` never narrows. |
| A call that no offer finder reads leaves the need with no offer and its Check unnarrowed, with no guard declared | An offer finder needs no guard |
| `azimuth structure lint` still gives a `link` row for a need of a finder that does not narrow | Lint still matches the links of such a finder. |
| A `guarded_by` that names no rule of the structure profile is a reading error | **A `guarded_by` that names no rule of the structure profile is a reading error.** |
| A finder whose guarding rule is broken outside the managed folders does not narrow | **A guarding rule passes only when it reports nothing, also outside managed folders.** |
| A guarding rule without planted cases still lets its finder narrow | Planning does not run its planted cases. |
| An edit of the slice that offers the route a need in a library area calls owes the Checks whose code part holds the unit of the need | The to end stays as the graph builder gives it. |
| A need in a library area whose address only an offer of a library area would meet leaves its Check unnarrowed, with the reason `unnarrowed, no offer` | A need for its address meets no offer, so the need's Check stays unnarrowed. |

## Step 29. Fingerprint parts under `parts-2`

| Behavior | Quote from the design |
| --- | --- |
| A result of a Check that a graph builder narrows stores under `parts` the digests of `claim`, `tests`, `operation`, `helpers`, `global`, `other`, `environment` and `method` | **A fingerprint is a hash of named parts:** claim, tests, operation, helpers, global, other, floor, environment, method. |
| An edit of the approval policy changes the `helpers` part of a Check of `ApprovePayout` and no other | an edit of the approval policy changes the helpers part of a Check of `ApprovePayout` |
| An edit of the slice changes the `operation` part | An edit of the slice `Payouts/ApprovePayout` changes its operation part. |
| An edit of a test file of the Check or of apparatus it reaches changes the `tests` part | the Check's test files and the apparatus they reach |
| An edit of a unit of the role setup that the Check holds changes the `helpers` part | the shared, private and setup units its code part reaches |
| An edit of global code, of what it uses, or of the schema changes the `global` part | global code, what global code uses, and the database schema |
| An edit of a file in no unit, or of a file the suite loads, changes the `other` part | files of no unit the Check owes, the files its suite names under `loads` |
| The method part of a narrowed Check changes when the builder's version changes, and the Check is owed | **The stack and its versions are part of the fingerprint.** |
| An edit of the structure profile changes the method part and owes every Check that the profile's builder narrows | The part holds the provider stack with its versions, the structure profile digest and the digests of the packages used. |
| An edit of a concern file of the structure profile does so too | The part holds the provider stack with its versions, the structure profile digest and the digests of the packages used. |
| A digest of each part is stored with the result of a narrowed Check | **The digest of each part is stored with the result.** |
| A fingerprint and its parts name the scheme `parts-2` | so the CLI moves from `parts-1` to `parts-2`. |
| A result stored under `parts-1` leaves its Check owed with the detail "method changed: `parts-1` became `parts-2`" | The owed reason names the scheme that changed, for example "method changed: `parts-1` became `parts-2`". |
| Every Check with such a result is owed once, also one whose files did not change | Every Check is owed once, with the method as the reason. |
| One `azimuth run` after the change of scheme keeps those Checks | the stored lists of files stay valid and one `azimuth run` settles it |
| The claim digests stay `text-1` and the file digests `file-1` | The claim digests stay under `text-1` and the file digests under `file-1` |
| `azimuth check show` of an owed Check names the changed part and the files of that part that differ | "An input changed" names the part and, for files, the files that differ. |
| `files_changed` of a narrowed Check holds only files among the Check's inputs, so a changed file of another slice is not in it | A Check's list is cut from the suite's list. |
| A suite that no graph builder reads is owed by an edit of any file in its repository, also a file of an area it does not start | Where it has no build closure, any edit in its repository does, because an area never narrows an input by itself. |
| Such a Check is owed with the reason "no builder reads this suite" | no graph builder reads the suite, and the edit is inside its build closure, or anywhere in its repository where it has no build closure |
| A project with no structure profile keeps the reason for every suite and every edit | **A suite that no graph builder reads is not narrowed among its Checks.** |
| The `method` of a stored result names the graph builder and its version | The part holds the provider stack with its versions |
| A second run on an unchanged tree keeps every narrowed Check | **A result is valid when it is a verified pass with a fingerprint equal to the current one.** |
| An edit of `.config/dotnet-tools.json`, which pins the adapter, owes every Check of the suite | **The core keeps the file that pins a suite's adapter an input of every Check of the suite.** |
| An edit of the project file owes every Check of a suite whose adapter is the adapter for `cargo test` or the command adapter | **The core keeps the file that pins a suite's adapter an input of every Check of the suite.** |
| An edit of a suite's own entry in the project file owes every Check of that suite, and owes no Check of another suite | **The digest of a suite's own `[[suite]]` table in the project file is an input of every Check of the suite.** |
| An edit of the project file that changes no suite's entry owes no narrowed Check of a suite whose adapter it does not pin, also where an area of code mounts the project file | It is never a file of the role other, whatever area mounts it. |
| An edit of a suite's own entry owes every Check of a suite that no graph builder reads, also where the suite lies in a repository that does not hold the project file | Its files part then ends with the line of its suite's own entry, as the part other does, so an edit of that entry owes the Check also where the project file lies in another repository. |
| The digest of model text names `text-1`, of a file `file-1`, and a fingerprint `parts-2` | **Every digest names the scheme that produced it.** |
| `method.schemes` holds `file-1`, `parts-2` and `text-1`, sorted by name, and not `record-1` | `schemes` holds the schemes that produce the fingerprint |
| `azimuth run` computes each Check's fingerprint before it starts an adapter | 1. The core computes each Check's input list and fingerprint from the tree. |
| A Check that no graph builder reads keeps the parts `claim`, `files`, `environment` and `method` | **Without a provider the fingerprint has four parts.** |
| A part with no file is stored with the digest of its name line alone | A part with no file holds only its name line |
| The fingerprint of a narrowed Check combines one line for each part in the order of `parts-2` | one line for each part, in the order `claim`, `tests`, `operation`, `helpers`, `global`, `other`, `floor`, `environment`, `method` |
| Raising the version of a graph builder changes the method part of every Check that a builder reads | then one line for each graph builder of the repository, sorted: `provider`, its name and its version |
| A file that holds units of two roles stands in the parts of both | A file stands in the part of each unit that holds it. |
| `method` of a stored result of a narrowed Check holds `providers` and `profiles` | also `providers`, each with `name` and `version` |
| An edit of a unit of a code role outside managed folders that the Check does not reach changes its `other` part | **What a Check owes and its code part does not reach stands in its part other.** |
| An edit of an unreadable file changes the `other` part of the Checks that it owes | That covers a unit outside managed folders, a file that no graph covers, and every file that an unnarrowed Check owes. |
| Raising the pin of the Playwright adapter in its `package.json` owes every Check of the suite | the `package.json` that lists the Playwright adapter |
| The `global` part of a Check of a suite that starts `worker` holds the global units of a library area that `worker` reaches | **Global code of a library area and what it uses join every Check whose suite starts a component that reaches the library.** |
| The `other` part of such a Check holds the files in no unit of that library area | **A suite uses a library area when the area holds the suite, or when the suite starts a component that reaches the library.** |

| Replaces | In |
| --- | --- |
| The digest of model text names `text-1`, of a file `file-1`, and a fingerprint `parts-1` | `1.md` |
| `method.schemes` holds `file-1`, `parts-1` and `text-1`, sorted by name, and not `record-1` | `1.md` |
| It computes each Check's fingerprint before it starts anything | `1.md` |

## Step 30. The floor

| Behavior | Quote from the design |
| --- | --- |
| An edit of a file that a suite counts and no Check of the suite has among its inputs owes one Check of the suite | An edit to files a suite counts that owes no Check of that suite owes the suite's Check with the fewest tests. |
| The Check it owes is the one with the fewest tests | The suite's floor Check is its Check with the fewest tests |
| Between two Checks with the same number of tests, the one whose id sorts first is the floor Check | between two with the same number, the one whose id sorts first |
| `azimuth check show` of the floor Check names the part `floor` | The fingerprint of the floor Check has one more part, floor |
| No other Check of the suite has a `floor` part | the digests of the files the suite counts that no Check of the suite has among its inputs; only the floor Check has it |
| An edit that owes another Check of the suite, through its inputs, leaves the floor Check kept | An edit to files a suite counts that owes no Check of that suite |
| A suite that the edit does not touch owes nothing, such as `website-tests` after an edit of `Common/PayoutExport` | A suite the edit does not touch owes nothing. |
| An edit of a unit that nothing references and no suite loads owes the floor Check of the suites that use its area | The digest of `Common/PayoutExport` sits in the floor part of that Check, so the edit makes it owed. |
| Adding a Check to the suite owes the floor Check once | When a Check is added or removed, the floor part changes, so the floor Check is owed once. |
| Removing a Check from the suite owes the floor Check once | When a Check is added or removed, the floor part changes, so the floor Check is owed once. |
| Adding a Check that covers no new file still owes the floor Check once | So adding or removing a Check changes it, also when no file moves in or out of it. |
| When another Check becomes the floor Check, the earlier floor Check is owed once too | When another Check becomes the floor Check, the part moves to that Check, and both are owed once. |
| A Check marked on a class of three tests counts three tests for the floor | **The core counts the tests of a Check in the graph,** |
| The files that a suite counts include the files of each library area it uses | The files a suite counts are the files of the areas it uses. |
| An edit of a file of the area `model` or of the project file owes no floor Check | The files of the area `model` and the project file are not among them. |

## Step 31. The reading commands run the graph builder

| Behavior | Quote from the design |
| --- | --- |
| `azimuth status` starts the graph builder of each structure profile with a `[builder]` | **The reading commands and lint run the graph builder, starting from its cache.** |
| `azimuth requirement show` starts it | **The reading commands and lint run the graph builder, starting from its cache.** |
| `azimuth check show` starts it | **The reading commands and lint run the graph builder, starting from its cache.** |
| `azimuth lint` starts it | `azimuth status`, the other reading commands, `azimuth lint` and `azimuth structure lint` run it |
| The builder that a reading command starts gets the same `--cache` folder as that of `azimuth structure units` | **The cache of a graph builder lives in the worktree, in `.azimuth/graph/<area>/`.** |
| `azimuth status` starts no test and no adapter | Running nothing means starting no test and no adapter. |
| `azimuth status` needs no network | They run nothing and need no network. |
| While the builder runs, a command prints "reading the code of area api" on standard error | While it runs, a command prints one line on standard error, such as "reading the code of area api" |
| With two areas it prints one such line for each | While it runs, a command prints one line on standard error, such as "reading the code of area api" |
| With `--json`, standard output holds the same one document and nothing from that line | and its document on standard output stays the same |
| With an area that has no structure profile, no line for it is printed and no builder is started for it | An area with no `profile` has no structure profile. |
| When the builder fails, `azimuth status` still answers, and the Checks of the suites that use the area are owed | When the builder fails, every file of its area takes the global fallback |
| It names the fault of the builder | and the command names the fault |
| It ends with status 0 | The reading commands end with 0 whenever they could answer |
| With a builder that fails, `azimuth lint` names the fault | When the builder fails, every file of its area takes the global fallback, and the command names the fault. |
| A document of another format than `graph-1` stops `azimuth status` with status 2 | A document of another format stops the command with exit status 2. |
| `azimuth run` asks each launch only for the Checks that the code part owes, so after an edit of one slice it does not ask for a Check that does not reach it | runs a lane: it plans and runs what is owed |
| The adapter that `azimuth run` starts is the command that the project file names, and `azimuth run` downloads nothing | The core starts that command and reads its report. |
| `azimuth run` starts the graph builder that a structure profile names | **The core starts a graph builder as a command and reads one document from its output.** |
| When a builder fails, `azimuth structure lint` ends with status 2 | A `structure` command ends with status 2, because it has no facts to show or judge. |
| When a builder fails, `azimuth lint` names the fault and ends as its findings say | name the fault on standard error, and end as they would without the fault |
| A builder that prints no document makes `azimuth status` answer with the global fallback | A builder fails when it is missing, ends with a failure or prints no document. |
| A key that the builder refuses stops `azimuth status` with status 2 | A document of another format, and a key that the builder refuses, stop every command with status 2. |
| Status in one repository starts the graph builder of a checkout that `.azimuth/checkouts.toml` names, for the Checks of that repository | **Status and `azimuth run --all` compute a Check of another repository as that repository would, with its graph builders.** |
| `azimuth change diff` starts the graph builder | `azimuth status`, the other reading commands, `azimuth lint` and `azimuth structure lint` run it |
| An edit of apparatus outside a suite's folder makes the change class C | it finds apparatus that lives outside the suite's folder and raises those files to class C |
| When the builder of an area fails, an edit of a file of that area makes the change at least class C | a doubt counts as the judge |
| An edit of a file that a builder could not read makes the change at least class C | a doubt counts as the judge |

| Replaces | In |
| --- | --- |
| It runs nothing and needs no network | `1.md` |
| It starts only the adapter command named in the project file and downloads nothing | `1.md` |

## Step 32. Why a Check is owed, and "would owe if managed"

| Behavior | Quote from the design |
| --- | --- |
| `azimuth plan` is a wrong command and ends with status 2 | **There is no `azimuth plan` command.** |
| `azimuth check show` prints why a Check is owed, beside the changed part and files | `azimuth check show <id>` prints why a Check is owed, beside the changed part and files. |
| `azimuth status --json` carries the same for every owed Check | `azimuth status --json` carries the same for every owed Check. |
| The `check-1` document of an owed Check holds `owed_by`, one entry for each reason, with `reason`, `files` and `units` | one entry for each reason of the table in Why a Check is owed, with `reason`, `files` and `units` |
| A Check owed by two kinds of edit has two entries | one entry for each reason of the table in Why a Check is owed |
| An edit of global code or of what it uses gives the reason `global` | an edit of global code or of what it uses |
| An edit of code that the tests reach by a need or a reference gives `reached` | an edit of code that the Check's tests reach by a need or a reference |
| An edit of the Check's test or of apparatus that it reaches gives `test` | an edit of the Check's test or of apparatus that the test reaches |
| A new migration gives `schema`, and the text names it | says "schema" and names the new migration |
| An edit of a unit that joins through a setup gives `setup` | an edit of code that joins through a setup |
| An edit of a file in no unit gives `fallback` | an edit of a file in no unit, or of a unit outside managed folders, which takes the global fallback |
| An edit of a unit of a code role outside the managed folders gives `fallback` | an edit of a file in no unit, or of a unit outside managed folders, which takes the global fallback |
| A deleted file owes only the Checks whose last result held it, and a Check whose tests never reached it stays kept | A deleted file owes the Checks whose last result held it among their inputs. |
| The entry of a deleted file gives `fallback` and holds `would_owe_if_managed` `true` | Their entry takes the global fallback and holds `would_owe_if_managed` `true`. |
| A deleted migration gives `fallback`, not `schema` | A deleted migration takes the fallback too, and not the reason schema. |
| The floor Check after an edit that owes no other Check gives `floor` | the edit owes no other Check of the suite, and this Check has the fewest tests |
| An edit of a file under `loads` gives `loaded` | an edit of a file that the suite names under `loads` |
| An edit of a file of a `[[reads]]` pattern whose reader the Check reaches gives `read by` | an edit of a file that a unit reads, as a `[[reads]]` entry of the structure profile says, where the Check reaches that unit |
| An edit while a test has a route that the builder could not read gives `unnarrowed, unread route` | a test has a route that the builder could not read |
| An edit while a test needs a route that no unit offers gives `unnarrowed, no offer` | a test needs a route that no unit offers |
| An edit while the builder failed gives `unnarrowed, builder failed` | the builder failed |
| An edit in the repository of a suite that no graph builder reads gives `no builder reads this suite` | no graph builder reads the suite, and the edit is inside its build closure, or anywhere in its repository where it has no build closure |
| `azimuth check show` of a Check owed by an edit of a unit of a code role outside the managed folders says what it would owe if managed | Planning also says what it would owe if those units were in managed folders, as "would owe if managed". |
| Its `fallback` entry holds `would_owe_if_managed` `true` when the Check reaches the unit | An entry whose reason is `fallback` also holds `would_owe_if_managed` |
| It holds `false` when the Check would be kept with the unit in a managed folder | `true` when the Check would still be owed if the units were in managed folders |
| `azimuth status --json` holds "would owe if managed" for such a Check too | `azimuth check show <id>` and `azimuth status --json` print it beside the other reasons. |
| Each owed Check of `status-2` holds `owed_by` | on each owed Check, the same entries as in `check-1` |
| `owed_by` holds no entry whose reason is "would owe if managed" | **"Would owe if managed" is no entry of `owed_by` of its own.** |
| `reason` of an owed Check whose input changed stays `an input changed`, and the words of the table stand in `owed_by` | **Reasons for owed:** an input changed |
| An edit while a marker of the Check enrolls no test that the graph holds gives `unnarrowed, unread test` | a marker of the Check enrolls no test that the graph holds |
| When the builder of the area that holds a suite fails, an edit gives its Checks `unnarrowed, builder failed` | When the builder of the area that holds the suite fails, the Checks of the suite take the reason `unnarrowed, builder failed`. |
| When the builder of another area that a suite uses fails, an edit of a file of that area gives the suite's Checks `fallback`, not `unnarrowed, builder failed` | When the builder fails, every file of its area takes the global fallback |
| An edit of a file in no unit of a library area gives `fallback` for the Checks of a suite that starts a component that reaches it | so an edit of `holidays.json` owes every Check of `api-tests` and of `worker-tests` |
| An edit of a global unit of a library area gives `global` for those Checks | An edit of `PayoutClock` owes every Check of `api-tests` and of `worker-tests`, and no Check of a suite that starts only `website`. |
| An edit of a schema unit of a library area gives `schema` for those Checks | An edit of one of them gives the reason schema. |
| An edit of a test outside the managed folders gives `test`, and owes only the Checks whose markers it carries | An edit of a test owes only the Checks whose markers it carries, with the reason `test`. |
| An edit of apparatus outside the managed folders that a test reaches gives `test`, and owes only the Checks whose tests reach it | An edit of apparatus that a test reaches owes only the Checks whose tests reach it, with the reason `test`. |
| An edit of apparatus outside the managed folders that a test reaches changes the `tests` part of the Checks whose tests reach it | They stand in the part tests of their Checks, as inside managed folders. |
| An edit of apparatus outside the managed folders that nothing reaches and no suite loads gives `fallback`, and owes every Check of the suites that use its area | **Apparatus outside managed folders that nothing reaches and no suite loads takes the global fallback.** |
| An edit of apparatus in a managed folder that nothing reaches and no suite loads owes only the floor Check | Inside a managed folder such apparatus is a finding that stops the merge, and an edit of it owes only the floor. |
| A file of a `[[reads]]` pattern whose reader is apparatus outside the managed folders that a test reaches owes only the Checks whose tests reach the reader, not every Check of its area | **An edit to a file under the pattern counts as an edit to the unit that reads it.** |

## Step 33. Default ranking

| Behavior | Quote from the design |
| --- | --- |
| `azimuth run` ranks a Check whose last result failed before every other owed Check | Checks that failed last time. |
| It ranks a Check whose own operation or test changed next | Checks whose own operation or test changed. |
| It ranks a Check whose referenced helper changed after those | Checks whose referenced helper changed. |
| It ranks a Check touched only through global or shared units last | Checks touched only through global or shared units. |
| Inside a group, a Check that never ran comes first | Inside a group, Checks that never ran come first |
| Among the Checks of a group that ran, the one whose tests took the shortest time comes first | Durations are stored and feed ranking and time limits. |
| Ranking changes the order only: the same Checks run, and none is kept by it | **Only an input provider can make a result kept.** |
| A Check whose claim changed ranks with the Checks whose own operation or test changed | The parts claim, tests and operation are its own operation or test |
| A Check with no result ranks in the second group, before the Checks of that group that ran | a Check with no result counts there too |
| A Check whose changed shared unit it references ranks in the third group | The part helpers is a referenced helper. |
| A Check whose only changed parts are global, other, floor, environment or method ranks last | Any other part puts the Check in the last group. |
| Between two Checks of equal time, the id that sorts first comes first | between two equal ones the id that sorts first comes first |

## Step 34. The harness log

| Behavior | Quote from the design |
| --- | --- |
| For a test of the .NET sample that hosts the API in the test process, `Azimuth.Context` writes each route that the host serves into `links/` of the folder that `AZIMUTH_READS` names, with the test's name | `Azimuth.Context` records each link that an in-process host serves during a test, with the name of the test |
| A gRPC method that the host's route table shows is written as a link of its published kind | It records routes, and the links of a published kind that the host's route table shows, such as a gRPC method. |
| The xUnit adapter does not read `links/` as component reads | The subfolder `links/` holds the records of the harness log, and the adapter does not read it for reads. |
| The report of the adapter holds `links`, one entry for each test with `test` and `links` | The adapter puts them into its report as `links`, one entry for each test, with `test` and `links`. |
| Each link has `kind` and `address`, with the address in the form of a `Link:` line | Each link has `kind` and `address`, and the address is in the kind's own form, as in a `Link:` line. |
| A test that sends two requests has both links in its entry | the result of a Check of `ApprovePayout` holds the test `ApprovesAPendingPayout` with the links |
| `result-1` keeps `links` in its body | `result-1` keeps `links` in its body, so the log lives in the store beside the result. |
| A report with `links` and a result with `links` keep the formats `adapter-report-1` and `result-1` | Both keep their numbers, as the context fields did. |
| `azimuth structure lint` reports a link of a result that no need finder read from the test, from its apparatus or from the code it reaches, and names the test and the link | A link that the finders did not read is a finding |
| A link that a need finder read, from the test or from apparatus it reaches, gives no finding | The core compares those links with the needs that the finders read from the test's code and from the apparatus it reaches. |
| A link of a second host in the test process that a need finder read in the code of the first host gives no finding: a test starts `api` and `partners`, and `ApprovePayout` calls `partners` | is read when a finder reads the call in the calling host |
| The Checks of that test narrow | Structure lint reports nothing, and the Checks of the test narrow. |
| The unit of `partners` that offers the route joins the code part of those Checks | The unit of `partners` that offers the route joins their code part. |
| A link that a need finder read in global code of a component that the suite starts gives no finding | global code and what it uses, and the units that the test reaches by needs and references |
| A need in a unit that only another test of the same Check reaches reads no link of this test | what the code part would hold for that test alone |
| When the builder cannot read a test's call, a link that a finder read only in the unit that the call reaches at run time is still a finding | although a finder read the call in `ApprovePayout` |
| The Checks of a test with such a link are owed by every edit | The Checks of that test do not narrow until a finder sees the call. |
| Their reason is `unnarrowed, unseen call` | the harness log holds a link that no need finder read from a test of the Check |
| A Check whose other tests have no such link narrows as before | The Checks of that test do not narrow until a finder sees the call. |
| Once a `[[need]]` entry reads the call, the Check narrows again | The Checks of that test do not narrow until a finder sees the call. |
| The passed result of the test stays passed | The test's own result stands. |
| Structure lint and planning read the links of the latest result of each Check, so a link of an older result alone counts for nothing | Structure lint and the planner read the links of the latest result of each Check. |
| A suite whose results hold no `links` gets one line from structure lint | structure lint says once for each suite that no harness log arrived |
| Its Checks still narrow by the finders | The Checks are planned from the need finders alone |
| A test against a running stack, such as a browser journey of `website`, has no links in the log | the log covers a test of `api` that creates a payout and then approves it, and not a browser journey of `website` |
| A need with a fixed segment reads a link whose segment is a parameter | is read by the need `api: POST /api/payouts/42/approve` |
| A need with a hole reads a link whose segment is a parameter | and by the need `api: POST /api/payouts/{}/approve` |
| A recorded route has no constraint on its parameters | The link holds the route as the host's route table shows it, without the constraints of its parameters. |
| The finding of an unread link names the file and the first line of the test | **The finding of an unread link stands at the file and the first line of the test.** |
| Inside a managed folder the finding of an unread link stops the merge | It stops the merge inside a managed folder, as every finding of structure lint does. |
| A gRPC link with no `[[need]]` entry of the kind `grpc` leaves its test's Checks unnarrowed, and the finding names the missing finder | **A link of a published kind that no need finder declares leaves the Checks of its test unnarrowed.** |
| A link that the host serves outside any test is not recorded | `Azimuth.Context` records each link that an in-process host serves during a test |
