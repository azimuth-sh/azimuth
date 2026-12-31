# alpha.14, mechanisms and the realization: behaviors

A row is one observable fact, and a test shows it. This list has no rows of prose. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built and has no row. This list covers steps 8 to 11 of the alpha.14 build order, one section for each step. Each section has three tables: the behaviors the step adds or changes, the older rows that the changed ones replace, and the older rows that the step removes. A table with no rows is left out. A row that is replaced or removed stands in its older list no longer.

Status of this list: read and accepted by a person on 2026-12-27.

## Step 8. Mechanism folders

| Behavior | Quote from the design |
| --- | --- |
| The model is read from mechanism folders under `azimuth/mechanisms/` | The model is three sibling folders: `azimuth/capabilities/`, `azimuth/mechanisms/` and `azimuth/patterns/`, each named for what it holds. |
| A mechanism folder holds its Requirements in `intent.md` and its Checks in `verification.md`, read as a capability's are | **A mechanism is a folder `azimuth/mechanisms/<name>/`, with the same files as a capability.** |
| A mechanism folder nested in another mechanism folder is read | Mechanisms nest exactly as capabilities do. |
| An `intent.md` that opens with `# Mechanism: <name>` and a purpose in prose is read with no reading error and no finding | It opens with `# Mechanism: <name>` and its purpose in prose. Its terms and its Requirements follow |
| A Requirement in a mechanism and a Requirement in a capability with one id are a reading error | **A Requirement id is unique in the whole project and does not contain the capability path.** |
| Two Requirements with one id in two mechanisms are a reading error | **A Requirement id is unique in the whole project and does not contain the capability path.** |
| A Requirement id of a pattern that is also the id of a Requirement in a mechanism is a reading error | A Requirement id of a pattern that is also the id of another Requirement in the project, in a capability, a mechanism or a pattern. |
| A Check in a mechanism and a Check in a capability with one id are a reading error | **A Check id is unique in the whole project too. A Scenario id is unique within its Requirement.** |
| A `Context:` line under a Requirement of a mechanism gives the launch of its Checks that condition | Everything said of a Requirement holds for one in a mechanism too: conditions, declarations, status, ids and lint. |
| A Check of a mechanism with no marked test is a lint finding | Everything said of a Requirement holds for one in a mechanism too: conditions, declarations, status, ids and lint. |
| `azimuth run` runs an owed Check of a mechanism | **A Check of a mechanism is an ordinary Check.** |
| `azimuth check run <id>` runs a Check of a mechanism | **A Check of a mechanism is an ordinary Check.** |
| A declaration at the top of a mechanism's `verification.md` applies to every Requirement of that mechanism | A declaration made for a mechanism applies to every Requirement of that mechanism and of the mechanisms nested in it, and a nested mechanism cannot turn it off. |
| A declaration at the top of a mechanism's `verification.md` applies to every Requirement of the mechanisms nested in it | A declaration made for a mechanism applies to every Requirement of that mechanism and of the mechanisms nested in it, and a nested mechanism cannot turn it off. |
| A nested mechanism cannot turn off a declaration of a mechanism above it | A declaration made for a mechanism applies to every Requirement of that mechanism and of the mechanisms nested in it, and a nested mechanism cannot turn it off. |
| `azimuth status` lists a Requirement of a mechanism that has less than full evidence | It lists every Requirement that has less than full evidence, with the reason |
| A Requirement of a mechanism has `mechanism` in its `status-2` entry, the folder path under `azimuth/mechanisms` | or under `azimuth/mechanisms` for a Requirement of a mechanism |
| The `status-2` entry of a Requirement of a mechanism has no `capability` | An entry holds exactly one of the two |
| The `status-2` entry of a Requirement of a capability has no `mechanism` | An entry holds exactly one of the two |
| The `requirement-2` document of a Requirement of a mechanism holds `mechanism` | `format`, and beside it the fields of one Requirement entry of `status-2` |
| `azimuth status` shows no state for a mechanism, only for its Requirements | **A mechanism has no status of its own.** Its Requirements have it |
| A Requirement added in a mechanism is on the added list of `change-2` | Everything said of a Requirement holds for one in a mechanism too: conditions, declarations, status, ids and lint. |
| A change to a mechanism's `intent.md` is class D | `intent.md`, a rigor declaration, the project file, an installed skill file |
| A change to a mechanism's `verification.md` is class C | `verification.md`, a file with a marker, any file inside a suite's folder |
| A change to a mechanism's `README.md` is class A | it is what remains |
| A declaration removed from the top of a mechanism gives one `rigor_lowered` entry for each Requirement whose required evidence goes down | from every level: under the Requirement, at the top of its capability or mechanism or of a capability above, and from its pattern. |
| A Requirement in a mechanism with a `Pattern: <name>` line is a use of that pattern | **A use is a Requirement in a capability or a mechanism that names a pattern.** |

## Step 9. The realization reader, choices and roots without a structure profile

| Behavior | Quote from the design |
| --- | --- |
| `azimuth lint` reports a Requirement whose review is required and that has no root | **A Requirement whose review is required and that has no root is a finding.** |
| A Requirement whose review is required only by a declaration at the top of its capability, and that has no root, is a lint finding | One at the top applies to every Requirement of the capability and of the capabilities nested in it |
| A Requirement whose review is not required and that has no `realization.md` gives no finding | **A Requirement whose review is not required needs no roots and no `realization.md`.** |
| An entry with a `Unit: file` line that names an existing file of its area is a root, and lint gives no finding | A `Unit:` line of the kind `file` or `folder`, which the core knows in every area |
| An entry with a `Unit: folder` line that names an existing folder of its area is a root, and lint gives no finding | A `Unit:` line of the kind `file` or `folder`, which the core knows in every area |
| An entry whose only lines are `Link:` and `Resource:` lines has no root | **Only `Unit:` and `Kind:` lines are roots for owned code.** |
| An entry whose only line is a `Search:` line has no root | The lines `Unit:` and `Kind:` are the code lines. |
| An entry whose only content is a choice has no root | The lines `Unit:` and `Kind:` are the code lines. |
| A `Unit:` line in the shared part of a mechanism is a root of every Requirement of that mechanism | and its code lines count for every Requirement of the mechanism. |
| A Requirement heading in `realization.md` is read at any heading level | Lint reads the structure word, not the heading level |
| A heading in `realization.md` that names no Requirement is a lint finding | lint names every place that disagrees |
| `azimuth lint` reports a `Unit: file` line that matches no file | **A name that matches nothing is a lint finding.** |
| `azimuth lint` reports a `Unit: folder` line that matches no folder | **A name that matches nothing is a lint finding.** |
| In an area with no structure profile, a `Unit:` line that names a kind other than `file` or `folder` is a lint finding | A `Unit:` line there that names a unit of a structure profile's kind, or a `Kind:` line, is a lint finding of its own |
| In an area with no structure profile, a `Kind:` line is a lint finding | A `Unit:` line that names a unit of a structure profile's kind, or a `Kind:` line, in an area with no structure profile |
| The message of that finding says that the line names a kind, that the area has no structure profile, and to use a `file` or `folder` unit | "this line names a kind, and the area has no structure profile. Use a `file` or `folder` unit." |
| A line that names a kind where no structure profile is does not also get the finding for a name that matches nothing | It is not reported as a name that matches nothing, which would send the author looking for a typo. |
| A `Unit:` line in the shared part of a capability's `realization.md` is a lint finding | **A capability's shared part holds only choices.** |
| A `Kind:`, `Link:`, `Resource:`, `Mechanism:` or `Search:` line in the shared part of a capability's `realization.md` is a lint finding | A line other than a choice in the shared part of a capability's `realization.md` |
| A choice in the shared part of a capability's `realization.md`, with its reason in the lines under it, gives no finding | A choice is written `- Choice:` followed by what was chosen, with its reason in the lines under it. |
| The shared part of a mechanism's `realization.md` may hold choices and every line of an entry with no finding for their place | A mechanism's shared part holds choices and every line of an entry |
| A mechanism's `realization.md` that opens with `# Mechanism: <name>`, a shared part and no entry is read with no finding | A shared part follows, which a mechanism always has, then an optional entry per Requirement |
| A pattern's `realization.md` with the Requirement heading, `Unit:` lines and choices is read with no finding | the Requirement heading, its roots and its choices |
| A `Checks:` or `Review:` line under a Requirement heading in `realization.md` is a reading error | **A declaration that stands where it has no meaning is a reading error.** |
| A `Reuse:`, `Suite:`, `Focus:`, `Context:`, `Pattern:` or `Fill:` line in `realization.md` is a reading error | **A declaration that stands where it has no meaning is a reading error.** |
| A change to the `realization.md` of a capability makes the class at least B | also roots or choices |
| A change to the `realization.md` of a mechanism makes the class at least B | also roots or choices |
| A change to `realization.md` alone puts no Requirement on the changed list of `change-2` | its text above its first Scenario, its capability, or its evidence declarations changed |

| Replaces | In |
| --- | --- |
| A change to `realization.md` makes the class at least B | `1.md` |
| It reports a Requirement that declares `Realization:` and has no root | `1.md` |
| It reports a root that names a unit or a kind, with a message that says the area has no profile | `1.md` |
| It reports a file root that matches no file | `1.md` |
| A pattern's `realization.md` holds the Requirement heading, its roots and its decisions | `patterns.md` |

| Removed | From | Why |
| --- | --- | --- |
| It reads nothing inside `realization.md` and reports nothing about it | `1.md` | The design's sentence covers increment 3 only. alpha.14 reads the choices and the lines of the file and lint reports them. |

## Step 10. `Mechanism:` lines and link ends in lint

| Behavior | Quote from the design |
| --- | --- |
| `azimuth lint` reports a `Mechanism:` line that names no mechanism | A `Mechanism:` line that names no mechanism |
| A `Mechanism:` line in a mechanism's shared part that names no mechanism is reported too | The line stands in the Requirement's entry or in the realization of a mechanism |
| `Mechanism:` lines of mechanisms that chain without a cycle give no finding | so lines may chain. |
| `azimuth lint` reports `Mechanism:` lines that form a cycle | They must not form a cycle. |
| Where no structure profile reads the mechanism's units, a `Mechanism:` line that no code of the entry reaches gives no finding | Where no structure profile reads the units of the mechanism, lint leaves the line to the reviewer. |
| A `Mechanism:` line changes nothing in the status of the Requirement that holds it | A mechanism line has no effect on the status of the Requirement that holds it. |
| `azimuth lint` reports an entry whose review is required and that holds only `Mechanism:` lines | An entry whose review is required and that holds only `Mechanism:` lines |
| That entry does not also get the finding for a Requirement with no root | An entry that holds only `Mechanism:` lines gets the finding for that case instead, because it says exactly what is wrong. |
| `azimuth lint` reports a `Unit:` line that names a unit which a mechanism named by the same entry already names | A `Unit:` line naming a unit that a named mechanism already names |
| `azimuth lint` reports a Requirement whose review is required and that names a mechanism with no review of its own | A Requirement whose review is required and that names a mechanism with no review of its own |
| A `Link: route <address>, <from> to <to>` line whose two ends are declared components gives no finding | **A `Link:` line names the kind, the address and the two ends:** |
| `azimuth lint` reports a `Link:` line whose from end names a component that the project file does not declare | A link end that names a component or a component side that the project file does not declare |
| `azimuth lint` reports a `Link:` line whose to end names a component that the project file does not declare | A link end that names a component or a component side that the project file does not declare |
| `azimuth lint` reports a `Link:` line whose end names a side that the component does not declare in `sides` | A link end that names a component or a component side that the project file does not declare |
| A link end with a declared side, written `website (browser)`, gives no finding | A side qualifies a component at a link end, written `website (browser)`. |
| A link end that is a declared external component gives no finding | An outside party may be an end. |
| Where no structure profile reads the area, a `Link:` line that no code bears out gives no finding | The review judges it where none does. |
| Where no structure profile reads the area, a `Resource:` line that no code defines or uses gives no finding | Where no graph builder reads an area, the line finds no units there and only tells the reviewer what the promise depends on. |

## Step 11. `azimuth change page`

| Behavior | Quote from the design |
| --- | --- |
| `azimuth change page` writes one static HTML page of the change in progress from the working tree | `azimuth change page` renders one static HTML page of the change in progress from the working tree, with no web server. |
| The page is written to `.azimuth/pages/change.html` in the worktree | **The page is written to `.azimuth/pages/change.html` in the worktree, again on every run.** |
| A second run writes the page again with the content of the tree at that run | again on every run. |
| `azimuth change page` prints the path of the page | The command prints the path of the page. |
| The page does not show in `git status` | `.azimuth/` is ignored by git, so the page never enters a commit. |
| The page shows the proposal before the Requirements | The page follows one reading order: the proposal, then each Requirement the change adds or changes, with its Scenarios, its entry in `realization.md` and its Checks |
| The page shows each Requirement that the change adds or changes, with its Scenarios | The page follows one reading order: the proposal, then each Requirement the change adds or changes, with its Scenarios, its entry in `realization.md` and its Checks |
| The page shows under each such Requirement its entry in `realization.md` | The page follows one reading order: the proposal, then each Requirement the change adds or changes, with its Scenarios, its entry in `realization.md` and its Checks |
| The page shows under each such Requirement its Checks | The page follows one reading order: the proposal, then each Requirement the change adds or changes, with its Scenarios, its entry in `realization.md` and its Checks |
| A pattern that the change edits appears once on the page, however many uses it has | each changed pattern appears once |
| The full text of each Requirement is folded under it on the page | and the full text of each Requirement is folded under it. |
| Content that is not committed yet is marked as not committed | Content that is not committed yet is marked as such. |
| With `--open` the command opens the page with `open` on macOS and with `xdg-open` on Linux | With `--open`, it also opens the page in the default browser: `open` on macOS, `xdg-open` on Linux |
| With `--open` and no browser to open, the command prints the path, says that it could not open the page and ends with status 0 | Where no browser can be opened, such as over SSH, the command still prints the path and says that it could not open it, with exit status 0. |
| The proposal on the page is the one of the change folder that the branch adds under `azimuth/changes/`, compared with its target | **The proposal is the one in the change folder that the branch adds under `azimuth/changes/`, compared with its target.** |
| A change folder that the target already has gives the page no proposal | **The proposal is the one in the change folder that the branch adds under `azimuth/changes/`, compared with its target.** |
| The page compares with the same base as `azimuth change diff` | The base is the one `azimuth change diff` uses. |
| With no change folder that the branch adds, the page says "no proposal" and shows the rest | With no such folder, the page says "no proposal" and shows the rest, as for a fix under a grant. |
| With several change folders that the branch adds, the command names them and ends with status 2 | With several, the command stops with exit status 2 and names them |
| `--change <name>` chooses one of several change folders | and `--change <name>` chooses one. |
| In a code repository, the change folder is read from the model checkout that `.azimuth/checkouts.toml` names | In a code repository, the folder is read from the model checkout that `.azimuth/checkouts.toml` names. |
| The page names, under the proposal, the initiative whose map lists the change, and shows that row | **Under the proposal, the page names the initiative whose map lists the change, and shows that row.** |
| A map under `azimuth/initiatives/finished/` that lists the change names its initiative on the page as well | The page computes both from the maps on the working tree, in `azimuth/initiatives/` and in `azimuth/initiatives/finished/`. |
| The page names an open initiative by its bare name, such as `partner-platform` | The page names an open initiative by its bare name. |
| The page names a finished initiative by its folder as it stands under `azimuth/initiatives/`, such as `finished/2026-12-18-partner-onboarding` | It names a finished one by its folder as it stands under `azimuth/initiatives/`, such as `finished/2026-12-18-partner-onboarding`. |
| A row that the working tree adds to a map, not committed yet, names its initiative on the page | The page computes both from the maps on the working tree |
| With no map that lists the change, the page says "no initiative's map lists this change" | **With no map that lists the change, the page says "no initiative's map lists this change".** |
| When the maps of two initiatives list the change, the page names both, each with its row | When the maps of two initiatives list the change, the page names both, each with its row. |
| A row `initiative <name>` does not make the page name an initiative for a change called `<name>` | A row `initiative <name>` lists no change. |
| With no proposal, the page names no initiative | With no proposal, the page names no initiative, because it has no change name to look for. |
| In a code repository, the maps are read from the model checkout that `.azimuth/checkouts.toml` names | The maps are read from the same checkout as the proposal. |
| On a reading error `azimuth change page` reports it and does not do its job | **A reading error stops every command. A finding fails only lint and the commit lane.** |
