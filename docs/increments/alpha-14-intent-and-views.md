# alpha.14, intent, initiatives and views: behaviors

A row is of one of two kinds. A row of behavior is one observable fact, and a test shows it. A row of prose says what a text tells its reader; its section begins with the words "Rows of prose", and no test reads the words of the text for it. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built and has no row. This list covers steps 43 to 59 of the alpha.14 build order, one section for each step. Before the steps, one section lists the field names and values that this list proposes. A section may end with a table of the rows of other lists that the design pass of 2026-12-30 already rewrote and that the step makes true; those rows keep their place in their lists.

Status of this list: accepted.

## Field names and values this list proposes

The design leaves these to the step that builds them. The maintainer accepted these.

| Field or value | Holds |
| --- | --- |
| `kind` of the finding for a Requirement with no `Reason:` line | `requirement without reason`, at the Requirement's heading in `intent.md` |
| `kind` of the finding for a `Reason:` line under a Scenario heading | `reason under scenario`, at the line |
| `kind` of the finding for a `Reason:` line in `verification.md` or `realization.md` | `reason outside intent`, at the line |
| `kind` of the finding for a cycle of initiatives | `initiative cycle`, at the row of the cycle in the map of the initiative whose name sorts first, with a message that names every initiative of the cycle in the order of the rows. One finding for each cycle |
| `kind` of the finding for rows in two maps that name one child | `child in two maps`, at the row in the map of the initiative whose name sorts first, with a message that names the child and every map whose row names it. One finding for each child |
| `kind` of the finding for rows in two maps that list one change | `change in two maps`, at the row in the map of the initiative whose name sorts first, with a message that names the change and every map whose row lists it. One finding for each change |
| `kind` of the finding for a copy of a child initiative that differs from its origin | `copy differs from its origin`, the kind that a change's copy already has, at the copy in the child's `sources/` |
| `kind` of the finding for a `Rejected:` line that is not indented under a choice, or gives no reason | `rejected line out of form`, at the line |
| `kind` of the finding for a generated part edited by hand | `view edited by hand`, at the digest line, with `stops_merge` `false` |
| `kind` of the finding for an embed of a view with no `output` | `embed of a view with no output`, at the embed line, with `stops_merge` `true` (design) |
| a question of a generator | one JSON object on one line with `ask` and the fields of that kind: `facts` with `fact`, `where`, `columns` and `count`; `units` with `area`, `kind` and `role`; `model` with `id` and `fields`; `capabilities`; `file` with `path`; `commits` with `id`. A question for another repository adds `repository` |
| an answer | one JSON object on one line with `answer`, or with `unknown` and the reason when the answer cannot be computed |
| `view-output-1` | `format`, `text`, `slots` (each with `id`, `inputs`, the indexes of its questions in the read log, `instructions` and `max_lines`) and `blind_spots` |
| the `.reads` file | one JSON document in the canonical form of RFC 8785: `format` `view-reads-1`, `view`, `method`, `questions` (each with the question and the `view-1` digest of its answer) and `slots` (each with `id` and the indexes of its inputs) |
| `view-slot-1` | `view`, `slot`, `writer`, `model`, `effort`, `inputs` and `text`. For a README (design) `view` is `readme:<path>`, and `slot` and `text` are absent |
| the counts of READMEs in `views` of `status-2` | `readmes`, the stale READMEs counted by state, beside `code` and `slots` |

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

## Step 45. Copy lint reads `sources/`

| Behavior | Quote from the design |
| --- | --- |
| A change folder's `sources/initiative.md` that differs from the initiative's `initiative.md` gives no finding | `sources/initiative.md` is not compared |
| A change folder's `sources/initiative.md` with no `sources/initiative.md` in the initiative gives no finding | `sources/initiative.md` has no origin to compare with, because the initiative changes after the change starts. |
| A backticked text in the Sources part that starts with `snapshots/` and names no file gives no finding | a path there is a text in backticks that starts with `sources/` |
| A path `sources/initiative.md` in the Sources part with no such file in the change folder is reported | a path in the Sources part of a proposal that names no file |

| Made true here | In |
| --- | --- |
| `azimuth lint` reports a copy in a change's `sources/` that differs from its origin | `alpha-14-structure.md:538` |
| A copy that holds the same bytes as its origin, under the same path inside `sources/`, gives no finding | `alpha-14-structure.md:539` |
| The copy is compared with the file under the same path in `sources/` of the initiative whose map lists the change | `alpha-14-structure.md:540` |
| A copy that differs from its origin in an initiative under `initiatives/finished/` is reported | `alpha-14-structure.md:541` |
| A snapshot of a change with no initiative, which has no origin, gives no finding for a copy | `alpha-14-structure.md:542` |
| The three rows whose quote says that a path of the Sources part starts with `sources/` | `alpha-14-structure.md:545` to `:547` |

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
| `azimuth lint` reports a copy in the `sources/` of an open child initiative that differs from the file under the same path in its parent's `sources/` | A copy in the `sources/` of an open child initiative that differs from its origin in the initiative whose map names the child |
| A copy in a child's `sources/` with the bytes of its origin in the parent gives no finding | The origin of a copy in a child's `sources/` is the file under the same path in `sources/` of the initiative whose map names the child. |
| A file in a child's `sources/` is never compared with the parent's `initiative.md` | The parent's `initiative.md` stands outside `sources/`, so it is never an origin. |
| A child's `sources/initiative.md` that differs from `sources/initiative.md` in the parent is reported, as any other copy is | A child copies no `initiative.md`, so every file in its `sources/` is compared in the same way. |
| A snapshot in a child's `sources/` that the parent does not hold gives no finding | A snapshot that the parent does not hold has no origin, and gives no finding. |
| A snapshot in an initiative that no map names gives no finding | The origin of a copy in a child's `sources/` is the file under the same path in `sources/` of the initiative whose map names the child. |
| A copy in a child under `azimuth/initiatives/finished/` is not read | **Lint also reads the copies of the open initiatives, the folders at the top of `azimuth/initiatives/`.** |
| A copy of a change listed in a child's map is compared with the child's `sources/`, and not with the parent's | The origin of a copy is the file under the same path in `sources/` of the initiative whose map lists the change, in `initiatives/` or in `initiatives/finished/`. |
| `azimuth lint` reports a child initiative that rows in the maps of two open initiatives name | Rows in two maps that name one child are a lint finding |
| Rows in three maps that name one child give one finding, which names the child and the three maps | Rows in two maps that name one child initiative |
| The finding for a child in two maps makes `azimuth lint` end with status 1 | A finding fails only lint and the commit lane. |
| Rows in two maps that name an initiative with no folder are reported as well | Rows in two maps that name one child are a lint finding |
| A child that the row of one map names gives no finding | a child copies from one parent |
| A row in a map under `azimuth/initiatives/finished/` and a row in an open map that name one child give no finding | The maps at the top of `azimuth/initiatives/` |
| `azimuth lint` reports a change that rows in the maps of two open initiatives list | Rows in two maps that list one change are a lint finding too |
| Rows in three maps that list one change give one finding, which names the change and the three maps | Rows in two maps that list one change |
| The finding for a change in two maps makes `azimuth lint` end with status 1 | A finding fails only lint and the commit lane. |
| A row in a map under `azimuth/initiatives/finished/` and a row in an open map that list one change give no finding | The maps at the top of `azimuth/initiatives/` |
| While two maps list a change, a copy that equals the file of either initiative gives no finding | While two maps list the change, a copy that equals the file of either initiative gives no finding. |

## Step 46. The three skills follow the initiative form and `Reason:` lines

Rows of prose: a person reads the text, and one test for each skill compares the whole text with what that person accepted. Besides these rows, the step makes true the rows of prose that the design pass of 2026-12-30 rewrote: 19 in `2-initiative-skill.md`, 14 in `2-exploration-skill.md` and 6 in `2-follow-up.md`.

| Behavior | Quote from the design |
| --- | --- |
| The change skill says that a change with no initiative keeps the person's request in the Outcome of its proposal, and has no request file | A change with no initiative keeps the person's request in the Outcome of its proposal. |
| The change skill says that the person reads the Outcome at the proposal stop, so the request stands in words that the person agreed to | The person reads the Outcome at the proposal stop, so the request stands in words that the person agreed to. |
| The change skill says that `sources/initiative.md` is the initiative as it stood when the change started | `sources/initiative.md` is the initiative as it stood when the change started. |
| The change skill says that the proposal cites the sections of `sources/initiative.md` by their headings | The proposal cites its sections by their headings. |
| The change skill says that `sources/initiative.md` is not compared with the initiative by lint | `sources/initiative.md` has no origin to compare with, because the initiative changes after the change starts. |
| The change skill says that when the person chooses an initiative, the Outcome becomes the request at the top of `initiative.md` | When the person chooses an initiative at that stop, the Outcome becomes the request at the top of `initiative.md`. |
| The initiative skill says that a decision changes a section of `initiative.md` and adds a line to `decisions.md` in the same commit | A decision changes a section of `initiative.md` and adds a line to `decisions.md` in the same commit |
| The initiative skill says that a change never copies `decisions.md`, and a proposal never cites it | A change never copies `decisions.md`, and a proposal never cites it |
| The initiative skill says that `decisions.md` stays with the initiative, also in `initiatives/finished/` | `decisions.md` stays with the initiative, also in `initiatives/finished/` |
| The initiative skill says that a section carries no line that says who agreed to it | A section carries no line that says who agreed to it. |
| The initiative skill says that `sources/` holds only snapshots of outside pages, each with its address, version and date at the top | One snapshot is one file in `sources/`, with its address, version and date at the top |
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
| The initiative skill says that a child copies only the snapshots that its row names, never `initiative.md` and never `decisions.md` | It never copies `initiative.md` or `decisions.md` |
| The initiative skill says that a child reads the sections of its parent's `initiative.md` that its row names, where they stand, because the parent cannot finish before the child | A child reads the sections of its direct parent's `initiative.md` that its row names, where they stand |
| The initiative skill says that a child finds its parent as the initiative whose map has the row `initiative <name>` with the child's name | A reader finds the parent of a child only by searching the maps for `initiative <name>`. |
| The initiative skill says that where the parent and the child say different things neither wins, and nobody corrects the parent | Where the parent and the child say different things, neither wins |
| The initiative skill says that a row that names a child is finished when the child's folder stands under `azimuth/initiatives/finished/` on the target branch | A row that names a child is finished when the child's folder stands under `azimuth/initiatives/finished/` on the target branch |
| The initiative skill says that "After" names a child as `initiative <name>`, and that a row after a child waits for the whole child | In "After", a child is named as in its first column, `initiative <name>`. |
| The exploration skill says that a part that needs several changes of its own is cut as one row that names a child initiative | **A part that needs several changes of its own is cut as one row that names a child initiative.** |
| The exploration skill says that the exploration of a child starts from its row, copies the snapshots that the row names and no `initiative.md`, reads the sections of the parent's `initiative.md` that the row names where they stand, and then writes the child's request | It first copies the snapshots that the row names into the child's `sources/`. |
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

## Step 48. `Rejected:` lines

| Behavior | Quote from the design |
| --- | --- |
| A `Rejected:` line under a choice in a Requirement's entry of `realization.md` gives no finding | A line `Rejected: <alternative>, <why>` under a choice names an alternative that the team turned down, and why. |
| A `Rejected:` line under a choice in the shared part of a capability's `realization.md` gives no finding | A `Rejected:` line belongs to the choice above it, so it may stand in a shared part. |
| A choice with two `Rejected:` lines, and a choice with none, give no finding | A choice may have several, one line each, and none is required. |
| `azimuth lint` reports a `Rejected:` line that is not indented under a choice | A `Rejected:` line that is not indented under a choice, or that gives no reason after the alternative, is a lint finding. |
| `azimuth lint` reports a `Rejected:` line with no reason after the alternative | A `Rejected:` line that is not indented under a choice, or that gives no reason after the alternative, is a lint finding. |
| `azimuth review brief` prints the `Rejected:` lines of a choice with the choice | The review guards them as it guards the choice. |
| An edit of a `Rejected:` line under a choice of a Requirement whose review is required makes that review stale | The review guards them as it guards the choice. |

## Step 49. Declared views, the generator protocol and `azimuth view build`

| Behavior | Quote from the design |
| --- | --- |
| `azimuth view build <view>` runs the generator of a `[[view]]` of `azimuth/views.toml` that has a `name` and a `generator` | Each `[[view]]` has a `name` and a `generator`, and may have `output`, `blocks` and `params`. |
| A team's generator is named by its path in the repository | A team's generator is a path in the repository. |
| The generator runs with no shell, in an empty folder of its own | The core starts the generator as a command, with no shell, in an empty folder of its own |
| A generator that opens a file of the repository by a relative path finds nothing | so a generator that opens a file of the repository by a relative path finds nothing |
| Before any question, the generator reads one line `view-input-1` with the name of the view and its `params` | Before any question, the core writes one line on the generator's standard input with the format `view-input-1`, the name of the view and its `params`. |
| The line `view-input-1` has the fields `format`, `view` and `params` | Its fields are `format`, `view` and `params`, which is `{}` for a view with none. |
| For a view with no `params`, `params` is `{}` | Its fields are `format`, `view` and `params`, which is `{}` for a view with none. |
| Each line that the generator writes before its last is a question, and the core answers it with one line on the generator's standard input | the core writes each answer as one line on the generator's standard input |
| The generator's last line names `view-output-1` and gives the text of the view | The generator's last line names the format `view-output-1` and holds the text, the slots and the blind spots. |
| A question for facts with a `where` test is answered with the rows that pass it | facts with the `where` tests of structure rules |
| A question for units is answered with the units of the graph | facts with the `where` tests of structure rules, units, model elements by id |
| A question for a Requirement by id is answered with the fields it asks for | model elements by id |
| A question for the capability tree is answered with the folders of capabilities and mechanisms | the capability tree |
| A question for the text of a file is answered with its text | the text of a file |
| With `output`, the view is written to that path in `azimuth/views/` | The output is a file in `azimuth/views/`. |
| Beside it the command writes the read log, the file with the same name and the extension `.reads` | The read log is the file with the same name and the extension `.reads` |
| The read log holds each question with the digest of its answer | The questions with the digests of their answers are the view's read log. |
| A view with no `output` is written into `.azimuth/views/` | A view with no `output` is computed on demand into `.azimuth/views/`, which git ignores. |
| The output starts with a digest line that names the view and holds the inputs, method and text digests | The line names the view and holds the inputs digest, the method digest and the digest of the generated text. |
| The inputs digest is SHA-256 over the canonical read log | The inputs digest is SHA-256 over the read log in the canonical form of RFC 8785. |
| The inputs and method digests are written with the scheme `view-1` | The digests follow the scheme `view-1`. |
| The method digest of a team's generator changes when a file of the generator changes | The method digest covers the generator's name and version, or the object ids of the files of a team's generator, and the scheme names. |
| With no name, `azimuth view build` builds every view of `views.toml` | `azimuth view build [<view>...]` |
| `azimuth change diff` gives class A to a change that edits only `azimuth/views.toml` | `views.toml` is class A, as is every file in `azimuth/views/`, because a view judges nothing. |
| `azimuth change diff` gives class A to a change that edits only a file in `azimuth/views/` | `views.toml` is class A, as is every file in `azimuth/views/`, because a view judges nothing. |
| An unknown key in `views.toml` is a reading error | an unknown key, or a field of the wrong TOML type |
| A field of `views.toml` of the wrong TOML type is a reading error | an unknown key, or a field of the wrong TOML type |
| Two views with one `name`, or with one `output`, are a reading error | Two views with one `name` or one `output`. |
| A `builtin:` generator that Azimuth does not ship is a reading error | A `builtin:` generator that Azimuth does not ship, or a team's generator whose path names no file. |
| A team's generator whose path names no file is a reading error | A `builtin:` generator that Azimuth does not ship, or a team's generator whose path names no file. |
| An `output` outside `azimuth/views/` is a reading error | An `output` outside `azimuth/views/` |

## Step 50. `azimuth view list`, `azimuth view check` and a hand edit

| Behavior | Quote from the design |
| --- | --- |
| Right after `azimuth view build`, `azimuth view list` shows the view's generated part `current` | shows each view with the state of its generated part, `current`, `stale`, `edited` or `unknown` |
| After an edit that changes an answer the view used, the view is `stale` | A view goes stale only when an answer that it used changes. |
| After an edit that changes no answer the view used, the view stays `current` | A view goes stale only when an answer that it used changes. |
| `azimuth view list` runs no generator | No generator runs for that. |
| After an edit of a file of a team's generator, its view is `stale` | A new version of a generator makes each of its views stale once. |
| After a change of the view's `params` in `views.toml`, the view is `stale` | The method digest covers the `params` too, so a changed parameter makes the view stale. |
| After a hand edit of the generated part, the view is `edited` | A generated part edited by hand is shown as edited, and lint warns. |
| Each line of `azimuth view list` ends with the command that fixes the view | Each line ends with the command that fixes it. |
| `azimuth view list --json` prints `views-1` | `--json` prints `views-1` |
| Each entry of `views-1` has `name`, `output`, `blocks`, `code` and `slots`, and `code` holds `state` | `views`, each with `name`, `output`, `blocks`, `code` and `slots`. `code` holds `state`. |
| `azimuth view build <view>` makes an edited view `current` again | `azimuth view build <view>` writes the generated part again |
| `azimuth view check` replays the read logs and runs no generator | replays the read log of each view and each slot and compares the digests |
| `azimuth view check` writes no file | runs no generator and writes nothing |
| `azimuth view check` ends with status 1 for a view with `blocks = true` whose generated part is stale | It ends with status 1 only for a view with `blocks = true` whose generated part is stale, edited or unknown |
| `azimuth view check` ends with status 1 for a view with `blocks = true` whose generated part is edited | It ends with status 1 only for a view with `blocks = true` whose generated part is stale, edited or unknown |
| `azimuth view check` ends with status 0 for a stale view without `blocks = true` | It ends with status 1 only for a view with `blocks = true` whose generated part is stale, edited or unknown |
| `azimuth view check` ends with status 1 for a view with `blocks = true` that is unknown because its graph builder failed, and names what it could not read | For unknown it names what it could not read |
| `azimuth lint` reports a generated part edited by hand, and names the file and `azimuth view build <view>` | It only warns, and names the file and `azimuth view build <view>` |
| The text line of that finding ends with `(warns only)` | Its line in the text ends with `(warns only)`, as in structure lint |
| Its `stops_merge` in `lint-1` is `false` | each finding of `lint-1` gains `stops_merge`, which is `false` only for it |
| With only that finding, `azimuth lint` ends with status 0 | A finding that only warns fails nothing. |
| With only that finding, `azimuth run --lane commit` fails on nothing from lint | It fails no lane. |

## Step 51. Views in status and in the commit lane

| Behavior | Quote from the design |
| --- | --- |
| With a stale view, `azimuth status` prints one line that counts the views by state, such as "views: 1 stale" | such as "views: 1 stale, 2 slots pending" |
| The line of views never changes the exit status of `azimuth status` | The line never changes the exit status. |
| With every view current, `azimuth status` prints no line of views | The line appears only when a view, a slot or a README needs action |
| `status-2` has `views` with the counts of generated parts by state | `status-2` gains `views` with the same counts. |
| `views` leaves out the views that are current | leaves out the views and slots that are current |
| In a project that declares views and where nothing needs action, `status-2` has `views` as `{}` | always has `views`, and it is `{}` when nothing needs action |
| In a project with no `azimuth/views.toml` and no README with a digest line, `status-2` has no `views` | Another project has no `views`. |
| `azimuth run --lane commit` runs `azimuth view check` after lint and before the Checks | **The commit lane runs `azimuth view check` after lint,** so a CI job stays one command. |
| `azimuth run --lane commit` ends with failure when a view with `blocks = true` is stale | a view that fails `view check` |
| The output of the commit lane names `azimuth view check` as its second step | names lint as its first step and `azimuth view check` as its second |
| A stale view without `blocks = true` does not fail the commit lane | It ends with status 1 only for a view with `blocks = true` whose generated part is stale, edited or unknown |

| Made true here | In |
| --- | --- |
| It ends with failure on a finding that stops the merge | `1.md:229` |
| `azimuth run --lane commit` in a code repository ends with status 1 when lint finds a file in no area | `several-repositories.md:176` |

## Step 52. Slots

| Behavior | Quote from the design |
| --- | --- |
| A slot that the generator names stands in the view file between two markers | The slot's text stands in the committed view file between two markers |
| `azimuth view build` writes the markers of a slot that nobody has written, with no text between them | `azimuth view build` writes the markers of a slot that nobody has written yet, with no text between them. |
| When the generator stops naming a slot, `azimuth view build` removes the slot with its text and prints its id | When a generator stops naming a slot, `azimuth view build` removes the slot with its text and prints its id. |
| Before anybody writes it, `azimuth view list` shows the slot `pending` | nobody has written it |
| `azimuth view brief <view> <slot>` prints the slot's instructions and the answers of its inputs | prints what the agent needs: the instructions, the answers of the slot's inputs, the text around the slot, `max_lines`, and what changed since the last record |
| `azimuth view brief` prints the text around the slot and `max_lines` | prints what the agent needs: the instructions, the answers of the slot's inputs, the text around the slot, `max_lines`, and what changed since the last record |
| For a stale slot, `azimuth view brief` prints what changed since the last record | prints what the agent needs: the instructions, the answers of the slot's inputs, the text around the slot, `max_lines`, and what changed since the last record |
| `azimuth view record <view> <slot> --writer <name>` writes the text it reads on standard input between the slot's markers | takes the slot's text on standard input, checks it, writes it between the slot's markers |
| The opening marker then holds the digest of the slot's inputs and the digest of its text | The opening marker holds the digest of the slot's inputs and the digest of its text. |
| A text that names in code format a component that no answer holds is refused, and the command names it | A name that names nothing, or a text that is too long, makes the command refuse, and the command names the problem. |
| A text that names in code format a component, a Requirement id or a file that the answers hold is accepted | Every name in code format must name something in the answers of the slot's inputs: a component, a side, a Requirement id, a unit, a resource, a term or a file. |
| A text longer than `max_lines` is refused | The text must fit in `max_lines`. |
| A name written without code format is not checked | A name written without code format escapes it |
| A refused text leaves the view file unchanged | A name that names nothing, or a text that is too long, makes the command refuse, and the command names the problem. |
| `azimuth view record` writes a `view-slot-1` record to the outbox with the view, the slot, the writer, the model, the effort and both digests | The record has the format `view-slot-1` and holds the view, the slot, the writer, the model, the effort and both digests. |
| `--model` and `--effort` go into the record | An agent adds `--model` and `--effort`, as for a review. |
| `azimuth sync` moves the `view-slot-1` record into the store | It goes to the outbox, the store and the server, as a review round does. |
| After the record, `azimuth view list` shows the slot `current` | the answers of its inputs give the digest in its marker, and its text gives the text digest |
| After an edit that changes an answer of the slot's inputs, the slot is `stale` | an answer of its inputs changed |
| After a hand edit of the slot's text, the slot is `edited` | its text differs from the text digest in its marker |
| When a graph builder fails on a question of its inputs, the slot is `unknown` | an answer cannot be computed, for example because a graph builder failed or a checkout is missing |
| `azimuth view build` leaves the text of a written slot as it was | It never touches the text of a slot |
| After an edit of the slot's instructions in a team's generator, the slot stays `current` | An edit of a generator's instructions leaves its slots current. |
| `azimuth view check` ends with status 0 when only a slot of a view with `blocks = true` is stale or pending | A slot never stops the merge, because only an agent can write it again. |
| `azimuth view list` shows the state of each slot under its view | and the state of each slot |
| Each slot in `views-1` has `id` and `state` | Each slot has `id`, `state` and `review` |
| The line of views in `azimuth status` counts the pending slots | such as "views: 1 stale, 2 slots pending" |

## Step 53. READMEs as views

| Behavior | Quote from the design |
| --- | --- |
| `azimuth view list` shows a capability's `README.md` with a digest line at its top | A digest line at its top holds the digest of those inputs, written `<!-- azimuth readme inputs view-1:<hex> -->`. |
| `azimuth view list` shows a README with no digest line as `pending` | and pending when it has no digest line |
| A pending README is not counted by `azimuth status`, so a project whose only README is pending prints no line of views | A pending README is shown by `azimuth view list` and not counted by `azimuth status`. |
| A project whose only view is a README with a digest line has `views` in `status-2` | A project that declares views in `azimuth/views.toml`, or has a README with a digest line, always has `views` |
| After a Requirement of the capability is added, the README is stale | A Requirement is added, removed or renamed |
| After a Requirement of the capability is removed, the README is stale | A Requirement is added, removed or renamed |
| After the title of a Requirement of the capability changes, the README is stale | Its inputs are its shape: the Requirement ids and titles, the root names and the direct children that the table above names. |
| After a root of the capability is added, the README is stale | A root is added or removed |
| After a direct child capability is added, the README is stale | A direct child capability is added or removed |
| After the wording of a Scenario changes, the README stays current | The wording of a Scenario changes |
| After an edit of code inside a root, the README stays current | Code inside a root changes |
| After a change in a capability two levels below, the README stays current | Anything changes deeper in the tree |
| `azimuth view record readme:<path> --writer <name>` writes the new digest line, and the README is current again | writes the new digest line and a `view-slot-1` record with no slot and no text digest |
| `<path>` is the folder of the README under `azimuth/`, as `capabilities/<capability>` or `mechanisms/<mechanism>` | `<path>` is the folder of the README under `azimuth/` |
| It writes a `view-slot-1` record to the outbox with no slot and no text digest | writes the new digest line and a `view-slot-1` record with no slot and no text digest |
| It reads no standard input | For a README the command reads no standard input, because the README is its own text. |
| A stale README does not make `azimuth view check` end with status 1 | It is shown and never blocks. |
| The line of views in `azimuth status` counts stale READMEs apart, such as "READMEs: 2 stale" | and it counts READMEs apart |
| A mechanism's `README.md` goes stale when the shape of its mechanism changes | Its shape is the shape of its mechanism. |
| `azimuth view build` writes the generated part of a view between a README's embed lines | `azimuth view build` writes the generated part of that view between the two lines. |
| It runs the view's generator for the embedded part, also when the view's own file is out of date | It runs the view's generator for that and never copies the view's own file. |
| The embedded part goes stale when an answer in the read log of the embedded view's `.reads` file changes | A view that a README embeds has an `output`, and the embedded part is replayed with the read log in that view's `.reads` file. |
| `azimuth lint` reports an embed of a view with no `output`, at the embed line | An embed of a view with no `output` is a lint finding at the embed line |
| That finding has `stops_merge` `true`, and with it `azimuth lint` ends with status 1 | That finding stops the merge, because nobody could ever tell whether the embedded part is current. |
| `azimuth view build` leaves an embed of a view with no `output` as it is and names it | `azimuth view build` leaves that embed as it is and names it |
| A hand edit of an embedded part is shown as edited | The embedded part follows the rules of a generated part, so an edit by hand shows as edited. |

| Changed here | In |
| --- | --- |
| "`stops_merge` is `true` on each finding that is not about a view" becomes "`stops_merge` is `false` on a finding about an edited generated part of a view, and `true` on every other finding". The quote stays: "each finding of `lint-1` gains `stops_merge`, which is `false` only for it" | `alpha-14-intent-and-views.md:53` |

## Step 54. A generator reads the other checkouts

| Behavior | Quote from the design |
| --- | --- |
| A question for the facts of another repository is answered from the checkout that `.azimuth/checkouts.toml` names | A view reads the other checkouts of the project through `.azimuth/checkouts.toml`. |
| With that checkout missing, `azimuth view list` shows the view `unknown` | Where a checkout is missing, its answers are unknown, and so is the state of the view. |
| With that checkout missing, a slot whose inputs ask that repository is `unknown` | an answer cannot be computed, for example because a graph builder failed or a checkout is missing |
| With that checkout missing, `azimuth view check` ends with status 1 for a view with `blocks = true` that asked it | It ends with status 1 only for a view with `blocks = true` whose generated part is stale, edited or unknown |

## Step 55. A generator reads history and initiatives

| Behavior | Quote from the design |
| --- | --- |
| A question for the commits that touched a Requirement is answered with those commits | the commits that touched a model element |
| A commit that changes another Requirement of the same `intent.md`, and not this one, is not in the answer | A commit touched a model element when the element's text differs between the commit and its first parent. |
| After a new commit that touches the Requirement, a view that asked it is stale | A view goes stale only when an answer that it used changes. |
| A question for the text of an initiative's `decisions.md` is answered with its text | the maps and the `decisions.md` of initiatives |
| A question for the text of `azimuth/initiatives/<name>/map.md`, where `<name>` is a grandchild named by a row `initiative <name>` in a child's map, is answered with its text | Every initiative stands at `azimuth/initiatives/<name>/`, whatever its depth |

## Step 56. Built-in views: `container-map`, `capability-map` and `traceability`

| Behavior | Quote from the design |
| --- | --- |
| A view with `generator = "builtin:container-map"` is built with no file of the team | A built-in generator is written `builtin:<name>`. |
| `container-map` draws the components with their sides and the links between them counted by kind, as a Mermaid diagram | the components with their sides, and the links between them counted by kind, as a Mermaid diagram. |
| After a route's path is renamed and no link is added or removed, `container-map` stays current | A view goes stale only when an answer that it used changes. |
| `container-map` prints the unread calls and the areas with no structure profile | It prints what it cannot draw: unread calls and areas with no structure profile |
| `container-map` may name the slot `responsibility/<component>` for each component | optional: `responsibility/<component>`, one or two lines on what each component is for |
| `capability-map` shows the tree of capabilities and mechanisms with the ids and titles of their Requirements | the tree of capabilities and mechanisms, with the ids and titles of their Requirements |
| `capability-map` shows the counts of Scenarios and Checks, the `Mechanism:` lines and the uses of patterns | the counts of Scenarios and Checks, the `Mechanism:` lines and the uses of patterns |
| `traceability` shows for each Requirement its Scenarios and their Checks with their suites and marked tests | for each Requirement its Scenarios, their Checks with their suites and marked tests |
| `traceability` shows the declarations `Checks:`, `Review:` and `Focus:` of each Requirement | and the declarations `Checks:`, `Review:` and `Focus:` |
| A project fresh from `azimuth init` has no view, and `azimuth view list` lists none | `azimuth init` declares none |

## Step 57. Built-in views: `reasons`, `rules` and `resource-map`

| Behavior | Quote from the design |
| --- | --- |
| `reasons` lists the `Reason:` lines of every Requirement by capability and mechanism | the `Reason:` lines of every Requirement |
| `reasons` lists a Requirement with the unknown reason | An unknown reason stays visible in the index of reasons, see Views. |
| `reasons` lists every choice with its reason and its `Rejected:` lines | every choice with its reason and its `Rejected:` lines |
| `reasons` lists every structure rule with its `says`, by area | every structure rule with its `says`, by capability, mechanism and area |
| `reasons` marks a choice in the entry of a Requirement whose review is not required as unguarded | It marks each unguarded choice. |
| `reasons` does not mark a choice in the entry of a Requirement whose review is required | A choice is unguarded when no Requirement it applies to has a required review. |
| `reasons` does not mark a choice in the entry of a Requirement whose review is required by a `Review:` of its capability | A choice is unguarded when no Requirement it applies to has a required review. |
| `reasons` does not mark a choice in the shared part of a capability's `realization.md` when one Requirement of that file has a required review and the others have none | A choice in the shared part applies to every Requirement of the file, and to every Requirement of the capabilities or mechanisms nested in it. |
| `reasons` does not mark a choice in the shared part of a capability whose own Requirements have no required review, when a Requirement of a nested capability has one | A choice in the shared part applies to every Requirement of the file, and to every Requirement of the capabilities or mechanisms nested in it. |
| `reasons` marks a choice in the shared part of a capability when no Requirement of the file or of a nested capability has a required review | A choice is unguarded when no Requirement it applies to has a required review. |
| An entry with choices and no roots, under a Requirement whose review is not required, gives no reading error and no finding | It may still keep choices in its entry, with no roots, and those choices are unguarded. |
| A `realization.md` whose only entries hold choices for Requirements whose review is not required gives no finding | a Requirement's review is required, or a Requirement keeps a choice |
| `rules` lists for each area its structure rules with `says`, `level` and `applies_to` | for each area its structure rules with `says`, `level` and `applies_to` |
| `rules` lists each area's managed folders and the core rules by role | its managed folders, and the core rules by role |
| `resource-map` lists each resource with its kind and area | each resource with its kind and area |
| `resource-map` lists the units that define and the units that use each resource | the units that define it, the units that use it |
| `resource-map` lists the `Resource:` lines that name each resource | and the `Resource:` lines that name it |

## Step 58. `context` and the review kind `view-grounding`

| Behavior | Quote from the design |
| --- | --- |
| `context` draws the external components and the outside ends of links | The generated part draws the external components and the outside ends of links |
| `context` names the slots `actors` and `outside-systems` | `actors` and `outside-systems`, reviewed with `view-grounding` |
| The review kind `view-grounding` takes one slot as its subject, with the slot's text and its inputs as parts, each with a digest | Its subject is one slot, and its parts are the slot's text and its inputs, each with a digest. |
| `azimuth view review brief <view> <slot>` prints the slot's text, its inputs and the four questions | `azimuth view review brief <view> <slot>` prints the slot's text, its inputs and the four questions. |
| `azimuth view review record <view> <slot> --reviewer <name>` takes the findings as JSON on standard input | takes the findings as JSON on standard input, as `azimuth review record` does |
| `azimuth view review record` refuses a pending slot, writes no round, and names `azimuth view brief` | `azimuth view review record` refuses a pending slot, because it has no text to judge, and names `azimuth view brief`. |
| It writes a round of the format `review-1` whose kind is `view-grounding` and whose subject is the slot | writes a round of the format `review-1` whose kind is `view-grounding` and whose subject is the slot |
| Before any round, the slot's review is `none` | A slot's review is `none`, `current` or `stale` |
| After a round, the slot's review is `current` | A slot's review is `none`, `current` or `stale` |
| After an edit of the slot's text, its review is `stale` | it goes stale when the slot's text or inputs change |
| After a change of an answer of the slot's inputs, its review is `stale` | it goes stale when the slot's text or inputs change |
| A slot whose review is `none` or `stale` fails no lane | No gate waits for it by default. |
| Each slot in `views-1` has `review`, which is `none`, `current` or `stale` | `review`, which is `none`, `current` or `stale` |

## Step 59. The change skill on views

Rows of prose: a person reads the text, and one test compares the whole text with what that person accepted.

| Behavior | Quote from the design |
| --- | --- |
| It says that the agent writes a slot in its own session, as it does a review | The developer's agent writes a slot in its own session, as it does a review. |
| It says to run `azimuth view brief <view> <slot>` before writing the slot | `azimuth view brief <view> <slot>` prints what the agent needs |
| It says to record the slot with `azimuth view record`, with `--writer`, and with `--model` and `--effort` for an agent | An agent adds `--model` and `--effort`, as for a review. |
| It says to write every name in code format | the shipped instructions ask for code format on every name |
| It says never to edit a generated part by hand, to run `azimuth view build <view>` instead, and to put a text worth keeping into a slot or a README | a text that a person wants to keep goes into a slot or a README |
| It says that after a change of a capability's shape, the agent reads the stale README against the new shape, fixes it and runs `azimuth view record readme:<path>` | After a writer has read the README against the new shape and fixed it |
| It says that a slot is reviewed by an agent in a fresh session that did not write it, or by a person | The reviewer is an agent in a fresh session that did not write the slot, or a person. |
| It says that the reviewer runs `azimuth view review brief` and records with `azimuth view review record` | `azimuth view review record <view> <slot> --reviewer <name>` takes the findings as JSON on standard input |
