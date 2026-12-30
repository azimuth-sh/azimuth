# alpha.14, intent, initiatives and views: behaviors

A row is of one of two kinds. A row of behavior is one observable fact, and a test shows it. A row of prose says what a text tells its reader; its section begins with the words "Rows of prose", and no test reads the words of the text for it. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built and has no row. This list covers steps 43 to 59 of the alpha.14 build order, one section for each step. Before the steps, one section lists the field names and values that this list proposes. A section may end with a table of the rows of other lists that the design pass of 2026-12-30 already rewrote and that the step makes true; those rows keep their place in their lists.

Status of this list: steps 43 to 47 and 45b accepted; the later steps follow when they are read.

## Field names and values this list proposes

The design leaves these to the step that builds them. The maintainer accepted these.

| Field or value | Holds |
| --- | --- |
| `kind` of the finding for a Requirement with no `Reason:` line | `requirement without reason`, at the Requirement's heading in `intent.md` |
| `kind` of the finding for a `Reason:` line under a Scenario heading | `reason under scenario`, at the line |
| `kind` of the finding for a `Reason:` line in `verification.md` or `realization.md` | `reason outside intent`, at the line |
| `kind` of the finding for a cycle of initiatives | `initiative cycle`, at the row of the cycle in the map of the initiative whose name sorts first, with a message that names every initiative of the cycle in the order of the rows. One finding for each cycle |
| `kind` of the finding for rows in two maps that name one child | `child in two maps`, at the row in the map of the initiative whose name sorts first, with a message that names the child and every map whose row names it. One finding for each child |
| `kind` of the finding for a copy of a child initiative that differs from its origin | `copy differs from its origin`, the kind that a change's copy already has, at the copy in the child's `snapshots/` |

## Step 43. `Reason:` lines

| Behavior | Quote from the design |
| --- | --- |
| `azimuth lint` reports a Requirement of a capability whose `intent.md` has no `Reason:` line under it | A Requirement with no `Reason:` line is a lint finding, and the finding stops the merge |
| `azimuth lint` reports a Requirement of a mechanism with no `Reason:` line | This holds for a Requirement in a capability and in a mechanism. |
| The finding for a missing `Reason:` line makes `azimuth lint` end with status 1 | A Requirement with no `Reason:` line is a lint finding, and the finding stops the merge |
| `azimuth run --lane commit` ends with failure when a Requirement has no `Reason:` line | Fails on a finding that stops the merge |
| A Requirement in a file that the working tree did not change is reported as well | It holds for every Requirement, also one that a change does not touch |
| A Requirement with one `Reason:` line under its statement gives no finding | **Every Requirement has at least one `Reason:` line in `intent.md`, under its statement.** |
| A Requirement with two `Reason:` lines gives no finding | A Requirement may have several, one line each. |
| A `Reason:` line separated from the statement by a blank line still counts | `Reason:`, `Context:`, `Checks:`, `Review:`, `Focus:`, `Reuse:` and `Suite:` all read the same way. |
| `azimuth lint` reports a `Reason:` line under a Scenario heading in `intent.md` | A `Reason:` line under a Scenario heading is a lint finding |
| `azimuth lint` reports a `Reason:` line in `verification.md` | A `Reason:` line in `verification.md` or `realization.md` is a lint finding |
| `azimuth lint` reports a `Reason:` line in `realization.md` | A `Reason:` line in `verification.md` or `realization.md` is a lint finding |
| `azimuth lint` reports a `Reason:` line indented under a `- Choice:` in `realization.md` | A `Reason:` line in `verification.md` or `realization.md` is a lint finding |
| A Scenario with no `Reason:` line gives no finding | A Scenario has none. |
| `Reason: unknown; the code behaved so when the baseline was taken` gives no finding | Behavior found in existing code may say `Reason: unknown; the code behaved so when the baseline was taken` |
| A line `Reasn: ...` under a Requirement is reported as one or two letters away from a declaration word | The declaration words are `Reason`, `Context`, `Checks`, `Review`, `Focus`, `Reuse`, `Pattern` and `Fill`. |
| A use whose pattern's Requirement has a `Reason:` line, and that has none of its own, gives no finding | Lint reads the assembled Requirement, so a use whose pattern gives a reason needs none of its own. |
| A use that adds a `Reason:` line of its own beside its pattern's gives no finding | A use may add `Reason:` lines of its own. |
| A use with no `Reason:` line of its own, whose pattern gives none, is reported | `intent.md` alone, and for a use the assembled Requirement |
| `azimuth lint` reports a pattern's own Requirement with no `Reason:` line | A pattern's own Requirement needs a `Reason:` line, as every Requirement does. |
| `azimuth requirement show` prints the `Reason:` lines of a Requirement under its statement | **`azimuth requirement show` prints the `Reason:` lines under the statement, and `requirement-2` holds them as `reasons`, a list of texts.** |
| `requirement-2` holds `reasons`, the texts of the `Reason:` lines without the word | and `requirement-2` holds them as `reasons`, a list of texts |
| For a use, `reasons` holds the pattern's lines first and then the use's own | For a use, the list holds the pattern's lines first and then the use's own. |
| `azimuth change diff` lists a Requirement under `requirements.changed` when only its `Reason:` line changed | The line stands inside the Requirement's content |

## Step 44. `lint-1` says whether a finding stops the merge

| Behavior | Quote from the design |
| --- | --- |
| Each finding of `lint-1` has `stops_merge` | `findings`, each with `kind`, `file`, `line`, `message` and `stops_merge` |
| `stops_merge` is `true` on each finding that is not about a view | each finding of `lint-1` gains `stops_merge`, which is `false` only for it |
| Under `azimuth lint --all --json` each finding has `stops_merge` beside `repository` | Under `--all` each finding also has `repository`, the name of its repository |

| Made true here | In |
| --- | --- |
| It reports reading errors and findings, and ends with failure on a reading error or on a finding that stops the merge | `1.md:82` |
| With no finding that stops the merge it ends with status 0, with such a finding with 1, and on a reading error with 2 | `1.md:83` |
| Its document is `lint-1` with these fields | `1.md:84` |
| It ends with a failure status when there is a finding that stops the merge | `1.md:99` |
| With a finding that stops the merge it still runs every Check, and ends with failure | `1.md:231` |
| The command ends with status 1 when any repository has a finding that stops the merge | `several-repositories.md:186` |

## Step 45. Copy lint reads `snapshots/`

| Behavior | Quote from the design |
| --- | --- |
| A change folder's `snapshots/initiative.md` that differs from the initiative's `initiative.md` gives no finding | `snapshots/initiative.md` is not compared |
| A change folder's `snapshots/initiative.md` with no `snapshots/initiative.md` in the initiative gives no finding | `snapshots/initiative.md` has no origin to compare with, because the initiative changes after the change starts. |
| A backticked text in the Sources part that starts with `sources/` and names no file gives no finding | a path there is a text in backticks that starts with `snapshots/` |
| A path `snapshots/initiative.md` in the Sources part with no such file in the change folder is reported | a path in the Sources part of a proposal that names no file |

| Made true here | In |
| --- | --- |
| `azimuth lint` reports a copy in a change's `snapshots/` that differs from its origin | `alpha-14-structure.md:538` |
| A copy that holds the same bytes as its origin, under the same path inside `snapshots/`, gives no finding | `alpha-14-structure.md:539` |
| The copy is compared with the file under the same path in `snapshots/` of the initiative whose map lists the change | `alpha-14-structure.md:540` |
| A copy that differs from its origin in an initiative under `initiatives/finished/` is reported | `alpha-14-structure.md:541` |
| A snapshot of a change with no initiative, which has no origin, gives no finding for a copy | `alpha-14-structure.md:542` |
| The three rows whose quote says that a path of the Sources part starts with `snapshots/` | `alpha-14-structure.md:545` to `:547` |

## Step 45b. Child initiatives in the map

| Behavior | Quote from the design |
| --- | --- |
| `azimuth lint` reports two open initiatives whose maps name each other in rows `initiative <name>` | A cycle of initiatives through the rows of their maps is a lint finding. |
| `azimuth lint` reports a cycle of three open initiatives, each named in the map of the one before | A cycle of initiatives through the rows of their maps is a lint finding. |
| `azimuth lint` reports a row of a map that names the initiative of that map | A row that names the initiative of its own map is a cycle too |
| A cycle gives one finding, which names every initiative of the cycle | A cycle of initiatives through the rows of their maps, also a row that names the initiative of its own map |
| The finding for a cycle makes `azimuth lint` end with status 1 | A finding fails only lint and the commit lane. |
| A tree of three levels, a parent with a child that has a child of its own, gives no finding | **A row of the map may name a child initiative instead of a change, at any depth.** |
| Two parents' rows that reach one initiative by different paths, with no row back, give no cycle finding | A cycle of initiatives through the rows of their maps is a lint finding. |
| A row `initiative <name>` with no folder `azimuth/initiatives/<name>/` gives no finding | A row that names an initiative with no folder is no finding. |
| A map under `azimuth/initiatives/finished/` is not read for cycles | The maps at the top of `azimuth/initiatives/` |
| A row `initiative <name>` does not list a change called `<name>` for copy lint | The row's first column then holds `initiative <name>` in place of a change name. |
| `azimuth lint` reports a copy in the `snapshots/` of an open child initiative that differs from the file under the same path in its parent's `snapshots/` | A copy in the `snapshots/` of an open child initiative that differs from its origin in the initiative whose map names the child. |
| A copy in a child's `snapshots/` with the bytes of its origin in the parent gives no finding | The origin of a copy in a child's `snapshots/` is the file under the same path in `snapshots/` of the initiative whose map names the child. |
| A child's `snapshots/initiative.md` that differs from the parent's `initiative.md` gives no finding | The child's `snapshots/initiative.md` is not compared, as a change's is not. |
| A child's `snapshots/initiative.md` that differs from a `snapshots/initiative.md` in the parent gives no finding | The child's `snapshots/initiative.md` is not compared, as a change's is not. |
| A snapshot in a child's `snapshots/` that the parent does not hold gives no finding | A snapshot that the parent does not hold has no origin, and gives no finding. |
| A snapshot in an initiative that no map names gives no finding | The origin of a copy in a child's `snapshots/` is the file under the same path in `snapshots/` of the initiative whose map names the child. |
| A copy in a child under `azimuth/initiatives/finished/` is not read | **Lint also reads the copies of the open initiatives, the folders at the top of `azimuth/initiatives/`.** |
| A copy of a change listed in a child's map is compared with the child's `snapshots/`, and not with the parent's | The origin of a copy is the file under the same path in `snapshots/` of the initiative whose map lists the change, in `initiatives/` or in `initiatives/finished/`. |
| `azimuth lint` reports a child initiative that rows in the maps of two open initiatives name | Rows in two maps that name one child are a lint finding |
| Rows in three maps that name one child give one finding, which names the child and the three maps | Rows in two maps that name one child initiative |
| The finding for a child in two maps makes `azimuth lint` end with status 1 | A finding fails only lint and the commit lane. |
| Rows in two maps that name an initiative with no folder are reported as well | Rows in two maps that name one child are a lint finding |
| A child that the row of one map names gives no finding | a child copies from one parent |
| A row in a map under `azimuth/initiatives/finished/` and a row in an open map that name one child give no finding | The maps at the top of `azimuth/initiatives/` |

## Step 46. The three skills follow the initiative form and `Reason:` lines

Rows of prose: a person reads the text, and one test for each skill compares the whole text with what that person accepted. Besides these rows, the step makes true the rows of prose that the design pass of 2026-12-30 rewrote: 19 in `2-initiative-skill.md`, 14 in `2-exploration-skill.md` and 6 in `2-follow-up.md`.

| Behavior | Quote from the design |
| --- | --- |
| The change skill says that a change with no initiative keeps the person's request in the Outcome of its proposal, and has no request file | A change with no initiative keeps the person's request in the Outcome of its proposal. |
| The change skill says that the person reads the Outcome at the proposal stop, so the request stands in words that the person agreed to | The person reads the Outcome at the proposal stop, so the request stands in words that the person agreed to. |
| The change skill says that `snapshots/initiative.md` is the initiative as it stood when the change started | `snapshots/initiative.md` is the initiative as it stood when the change started. |
| The change skill says that the proposal cites the sections of `snapshots/initiative.md` by their headings | The proposal cites its sections by their headings. |
| The change skill says that `snapshots/initiative.md` is not compared with the initiative by lint | `snapshots/initiative.md` has no origin to compare with, because the initiative changes after the change starts. |
| The change skill says that when the person chooses an initiative, the Outcome becomes the request at the top of `initiative.md` | When the person chooses an initiative at that stop, the Outcome becomes the request at the top of `initiative.md`. |
| The initiative skill says that a decision changes a section of `initiative.md` and adds a line to `decisions.md` in the same commit | A decision changes a section of `initiative.md` and adds a line to `decisions.md` in the same commit |
| The initiative skill says that a change never copies `decisions.md`, and a proposal never cites it | A change never copies `decisions.md`, and a proposal never cites it |
| The initiative skill says that `decisions.md` stays with the initiative, also in `initiatives/finished/` | `decisions.md` stays with the initiative, also in `initiatives/finished/` |
| The initiative skill says that a section carries no line that says who agreed to it | A section carries no line that says who agreed to it. |
| The initiative skill says that `snapshots/` holds only snapshots of outside pages, each with its address, version and date at the top | One snapshot is one file in `snapshots/`, with its address, version and date at the top |
| The change skill says that every Requirement it writes has at least one `Reason:` line under its statement, one line for each reason | **Every Requirement has at least one `Reason:` line in `intent.md`, under its statement.** |
| The change skill says that a Scenario has no `Reason:` line | A Scenario has none. |
| The change skill says that a `Reason:` line stands only in `intent.md`, and a choice gives its reason in its own words | a reason belongs to a Requirement, and a choice gives its reason in its own words |
| The change skill says that behavior found in existing code may have the unknown reason, which a person approves like any reason | the team says that nobody knows the reason, and a person approves that like any reason |
| The change skill says that a changed `Reason:` line makes the approval of the Requirement owed again | a changed reason makes the approval owed again |
| The change skill says that a decision about how the system is built is a choice in the realization of the Requirement whose property it secures | **A decision about how the system is built is a choice in the realization of the Requirement whose property it secures.** |
| The change skill says that nobody makes a mechanism only to hold a decision | Nobody makes a mechanism only to hold a decision. |
| The change skill says that a choice may carry `Rejected: <alternative>, <why>` lines, indented under it, none required | A line `Rejected: <alternative>, <why>` under a choice names an alternative that the team turned down, and why. |
| The change skill says that a convention with no property of the system is a structure rule where a tool can enforce it, and otherwise a line of the team's instruction file for agents | Where a tool can enforce it, it is a structure rule. |
| The initiative skill says that a row of the map may name a child initiative instead of a change, as `initiative <name>`, at any depth | **A row of the map may name a child initiative instead of a change, at any depth.** |
| The initiative skill says that every initiative stands at `azimuth/initiatives/<name>/`, whatever its depth | Every initiative stands at `azimuth/initiatives/<name>/`, whatever its depth |
| The initiative skill says that the parent's row is the only link, and that a deleted row leaves the child with no parent | The parent's row is the only link. |
| The initiative skill says that a child copies `initiative.md` of its direct parent and the snapshots that its row names, never a grandparent's `initiative.md` and never `decisions.md` | It never copies the `initiative.md` of a grandparent, and never `decisions.md` |
| The initiative skill says that where the parent and the child say different things neither wins, and nobody corrects the parent | Where the parent and the child say different things, neither wins |
| The initiative skill says that a row that names a child is finished when the child's folder stands under `azimuth/initiatives/finished/` on the target branch | A row that names a child is finished when the child's folder stands under `azimuth/initiatives/finished/` on the target branch |
| The initiative skill says that "After" names a child as `initiative <name>`, and that a row after a child waits for the whole child | In "After", a child is named as in its first column, `initiative <name>`. |
| The exploration skill says that a part that needs several changes of its own is cut as one row that names a child initiative | **A part that needs several changes of its own is cut as one row that names a child initiative.** |
| The exploration skill says that the exploration of a child starts from its row, copies the parent's `initiative.md` and the snapshots that the row names, and then writes the child's request | It first copies `initiative.md` of the parent and the snapshots that the row names. |
| The exploration skill says that a fresh reader reads the row of a child as the child's exploration will | A fresh reader reads the row of a child as the child's exploration will. |
| The change skill says that a row that is cut again before its Intent step may become a row that names a child | **A row that is cut again before its Intent step may become a row that names a child.** |
| The change skill says that a row whose first column holds `initiative <name>` is no change | `initiative` says that the row is no change |
| The change skill says that before it moves an initiative to `azimuth/initiatives/finished/`, it counts a row that names a child as finished only when the child stands there on the target branch | A row that names a child is finished when the child's folder stands under `azimuth/initiatives/finished/` on the target branch |
| The initiative skill says that rows in two maps that name one child are a lint finding, because a child copies from one parent | Rows in two maps that name one child are a lint finding |
| The change skill says that a change of an initiative that is part of a tree of initiatives adds a leftover to the map of the initiative in that tree that the work belongs to | A change of an initiative that is part of a tree of initiatives adds a leftover to the map of the initiative in that tree that the work belongs to. |
| The change skill says that at the hand over it names the map that took a leftover, and that the person may choose another | At the hand over the agent names the map, and the person may choose another. |

## Step 47. Resource areas

| Behavior | Quote from the design |
| --- | --- |
| With `resources = { table = "payouts-db" }` on the `[[area]]` of `api`, the row of a table that the profile of `api` finds has `area` `payouts-db` | A resource of a mapped kind lives in the mapped area. |
| The same row has `edge_area` `api` and the unit where the builder found the edge | `edge_area` and `unit` say where the builder found the edge. |
| A setting of `api`, a kind with no entry, keeps `area` `api` and `edge_area` `api` | A resource of a kind with no entry lives in the area that the structure profile reads. |
| A table that `api` and `worker` both map to `payouts-db` gives rows with the same `area` and different `edge_area` | `area` is the area of the resource, and it is part of the resource's identity. |
| A rule over the fact `resource` may select rows by `edge_area` in `where` | `edge_area`, which is the area where the edge was found |
| A `resources` entry that names an undeclared area is a reading error, and every command ends with status 2 | An entry that names an undeclared area is a reading error. |
| A `resources` entry that names an area with a structure profile is a reading error | an entry that names an area with a profile is a reading error too |
| `azimuth status` and `azimuth lint` end with status 2 when a `resources` entry names an area that has a profile in the `repository.toml` of another checkout | an entry that names an area with a profile is a reading error too |
| The core applies the mapping to `resource` rows of a `graph-1` whose builder reports every edge in the area it reads | The core applies the mapping, so a graph builder reports each edge in the area it reads and knows nothing of `resources`. |
| A `resources` entry stands on the `[[area]]` of the project file, and the same structure profile reads two areas with different entries | The mapping stands on the `[[area]]` of the code, so one structure profile serves every project that uses it. |

| Made true here | In |
| --- | --- |
| `azimuth structure facts` prints each edge under `resource`, with `kind`, `name`, `area`, `edge_area`, `unit` and `edge` | `graph-builder-dotnet.md:240` |
| With no `resources` entry for its kind on the area, the `area` of a row is the area that the structure profile reads | `graph-builder-dotnet.md:246` |
| A rule over the fact `resource` judges the rows that the builder reports | `graph-builder-dotnet.md:247` |
