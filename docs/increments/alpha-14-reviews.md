# alpha.14, reviews and lint against the graph: behaviors

A row is of one of two kinds. A row of behavior is one observable fact, and a test shows it. A row of prose says what a text tells its reader; its section begins with the words "Rows of prose", and no test reads the words of the text for it. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built and has no row. This list covers steps 35 to 41 of the alpha.14 build order, one section for each step. Before the steps, one section lists the field names and values that this list proposes. Each section of a step has three tables: the behaviors the step adds or changes, the older rows that the changed ones replace, and the older rows that the step removes. A table with no rows is left out. A row that is replaced or removed stands in its older list no longer. The tests of steps 36 to 41 run the core over `graph-1` documents of the test graph builder; those of step 35 need no graph builder.

Status of this list: draft, revised by the maintainer's answers of 2026-12-31, not read.

## Field names and values this list proposes

The design names some of these, and a row marked "design" repeats it. The rest are left to the step that builds them, and each row marked "proposed" is a proposal for the maintainer to accept. The examples use the invented payouts product.

| Field or value | Holds |
| --- | --- |
| the options of `azimuth review brief` (design) | `<requirement>`, `--json` and `--reviewer <name>`. With `--reviewer`, the round before and the open findings are that reviewer's own. Without it, the brief is a first round: everything the review watches |
| the parts of a review (proposed names, one for each row of the design's table When a review is current) | `requirement`, `entry`, `shared`, `owned`, `mechanisms`, `resources`, `searches`, `tests`, `measuring`, `verification` and, for a use, `pattern`. A part with nothing in it holds only its name |
| `review-brief-1` (proposed) | `format`, `requirement`, `reviewer`, the name that `--reviewer` gave or absent, `round`, the number of the round that the brief is for, `watches`, one entry for each part with `part` and what it holds (`file` with `first_line` and `last_line` for a section of a model file; `units`, each with `area`, `unit` and `files`, for owned code, resources and measuring apparatus; `files` for owned code without a structure profile and for marked tests; `search` and `result` for each search), `read`, the files that this round reads, each with `file` and `why` (`changed`, or the names of the open issues about it), `questions`, the five fixed questions, `focus`, the `Focus:` questions, and `rules`, each with `id`, `says` and `reviewer_guide` |
| the text of `review brief` (proposed) | the form of the design's example: the header `review of <id>, round <n>`, then the groups `watches`, `read in this round` (from round 2), `questions`, and `rules over watched units`, or `rules over changed units` from round 2. Each `Focus:` question stands under `questions` after `Focus:` |
| the forms of a `Search:` line (the three forms and `, in <area>` design, the rest proposed) | `text "<expression>" in <glob>`, `lines "<expression>" in <glob>` and `fact <name>`. A text or lines search may end with `, in <area>`. The expression is a regular expression of the core's own matcher: literals, `.`, classes, `\d`, `\w`, `\s`, `\b` and their negations, `^`, `$`, groups, `|`, `*`, `+`, `?` and `{n,m}`, matched anywhere in a line; `\"` stands for a quote. The glob is a path pattern from the root of the repository that is searched, with `*` and `**` as in a structure profile. With `, in <area>` that is the repository of the area, and only files of the area are kept; without it, the repository that holds the model. A `fact` search takes no area and gives the rows of the fact from every area whose structure profile declares it |
| a `Search:` line in none of the three forms (design) | a reading error of `realization.md`: every command prints the message with the file and the line, and ends with status 2 |
| a `Search:` line whose `, in <area>` names an area that the project file does not declare (proposed) | a reading error, as an undeclared area is elsewhere. No design sentence, so no row |
| a lines search result (proposed) | one entry for each matching line: the path, `: ` and the line with its leading and trailing spaces cut |
| the measuring apparatus a review watches (design) | the apparatus with `measuring = true` that the tests of the Requirement's Checks reach |
| the rules over a unit (proposed) | each rule with a `reviewer_guide` of the structure profile that reads the unit, whose `applies_to` holds the unit or that has no `applies_to` |
| the input of `azimuth review record` (the list, `addition` and `fixed` design; the other entries proposed) | one JSON list on standard input. An entry has `kind`: `issue` and `remark` with `question`, `files`, `text`, and optionally `line` and `rule`; `focus` with `question`, the text of the `Focus:` line, and `answer`; `addition` with `line`, a line that the reviewer added to the entry; `fixed` with `issue`, the name of an issue that the same reviewer raised. `question` is one of `roots`, `choices`, `extra`, `scenarios`, `checks` and `focus`. An empty list is a round with the outcome accepted, for a Requirement with no `Focus:` line |
| the outcome of a round (`accepted` and `issues` design, the rule proposed) | `accepted` when no entry of the input is an issue, and `issues` otherwise |
| the refusals of `azimuth review record` (design) | an uncommitted change in a watched area or model file; the round limit; a `Focus:` question with no `focus` entry, named in the message; an `addition` whose line the committed entry does not hold; a `fixed` entry for an issue of another reviewer; a builder that failed. Each ends with status 2 and writes no record |
| `review-1` (the format and `fixed` design, the other fields proposed) | outer fields as every record: `actor` `this machine`, and one subject, `kind` `requirement`, `name` the Requirement id and `digest` the `watch-1` digest of its parts. The body holds `kind` `requirement`, `reviewer` with `name`, and `model` and `effort` for an agent, `round`, `outcome`, `parts`, one `watch-1` digest for each part, `read`, each file with `path` and its `file-1` id, `commit`, `answers`, each with `question` and `answer`, `additions`, `findings`, numbered from 1, each with `number`, `kind`, `question`, `files`, `text` and, where given, `line` and `rule`, a `late` that is `true` on an issue in a file that the round did not read, `fixed`, the names of the issues that the round fixes, and `apparatus`, the `file-1` id of each apparatus file without `measuring = true` that the Checks' tests reach. A stored record leaves an empty list out |
| the layout of `watch-1` (the name design, the layout proposed) | the digest of one part: SHA-256 over the part's name line, then, for a section of a model file, its raw bytes; for a group of files, one line for each file, sorted by path, with the object id and the path; for a search, one line for each entry of its result; for a graph search, each row as canonical JSON without `line`, sorted. The digest of all parts is SHA-256 over one line for each part, `<part> watch-1:<hex>`, in the order of the parts |
| the files that a round reads (proposed) | in a reviewer's first round of a count, every file that the review watches. In a later round, the files that changed since that reviewer's round before and the files of that reviewer's open issues |
| "changed since the round before" (proposed) | a watched file whose object id differs from its id in the reviewer's last round that read it, or that no round of the reviewer read |
| `reopen-1` and `withdrawal-1` (the formats design, the fields proposed) | the same outer fields and subject as `review-1`. The body of `reopen-1` holds `reason`. The body of `withdrawal-1` holds `issue`, the full digest of the record and the number, `reviewer` and `reason` |
| the name of an issue (the form design, the rule proposed) | `<digest>#<number>`. Commands print the first 4 hex characters of the record's digest, or more where 4 are not unique among the records here, and they take any unique prefix of 4 or more |
| the count of rounds (design) | the rounds of one reviewer since the later of the last `reopen-1` of the review and that reviewer's last round that left no open issue |
| `review` in `status-2` and `requirement-2` (`state`, `reason`, `detail`, `independence` design; `reviewers` proposed) | `reviewers`, one entry for each reviewer with a record in the current count, each with `name`, `model` and `effort` where given, `rounds` and `open`, the names of its open issues. `detail` of a stale review names the changed parts and then the changed files, such as `owned: Payouts/ApprovePayout.cs` |
| the text of a review in `azimuth status` and `azimuth requirement show` (proposed) | `review: current`, or `review: owed: <reason>` with the detail after it in parentheses. `azimuth requirement show` adds one line for each reviewer with its name, model and effort |
| the reason `reopened` (design) | after `stale` and before `round limit reached, a person decides`. `detail` is the text of `--reason` |
| the reason `builder failed` (design; the words of `detail` proposed) | after `never recorded` and before `stale, Checks failing`. `detail` is `the graph builder of <area> failed`. `review brief` and `review record` stop with status 2 and name the structure profile and the fault |
| the reason `not read here` (design; the words of `detail` proposed) | after `builder failed` and before `stale, Checks failing`. `detail` is `<repository> is not read here` |
| `review brief` and `review record` for a Requirement whose review is not required, or for an unknown id (proposed) | the command stops with status 2 and says why |
| `marks` of a Requirement in `status-2` and `requirement-2` (proposed) | one entry for each mechanism whose review is stale: `mark` `its mechanism's review is stale` and `mechanism`, the name of the mechanism |
| `notes` of a review (proposed) | a list. `apparatus changed since the review`, with `files`, present on a current review only when an apparatus file without `measuring = true` changed since the last round. `weak: cross-cutting`, on a review that is cross-cutting. The text prints each note in parentheses after the review's line |
| a cross-cutting review (design) | a review whose entry has a `Search: text` or `Search: lines` line, where no structure profile reads the areas that it watches |
| `unwatched_shared` in `status-2` (proposed) | each shared unit that no review watches, with `area`, `unit` and `file`, in a project with a structure profile. A shared unit is watched when the owned code of a Requirement whose review is required holds it |
| the `kind` of the findings of lint against the graph (proposed) | `root matches nothing`, `file unit of a claimed file`, `tests enter a component with no root`, `root no Check depends on`, `operation that is no root`, `link not in the graph`, `resource not in the graph` and `mechanism not borne out`. Each stands at the line in `realization.md`, and the finding about a component stands at the Requirement's heading there |
| a `Kind:` root and lint (design for the Checks; the rest accepted 2026-12-31) | a `Kind:` root counts as depended on when any unit of its kind is in the code part of a Check. A `Kind:` line on a declared kind with no units gives no finding. A kind name that the profile does not declare is `root matches nothing` |
| the operations that a Requirement's Checks depend on (design) | the operations whose offers the needs of the Checks' tests meet, and the operations that those tests reference directly. An operation that only apparatus reaches is not counted. "A root that no Check depends on" reads the whole code part |
| the lines of an area whose graph builder failed (proposed) | lint judges no line of `realization.md` against the graph of that area, and names the fault as for any other command |
| where lint holds a `Link:` or `Resource:` line against the graph (design) | a `Link:` line where a structure profile reads an area of its from component and an area of its to component; a `Resource:` line where a structure profile reads the line's area, or reads an area whose `resources` maps the line's kind to it. Where the builder of such a mapping area reports a name of that kind that it could not read, the lines of that kind and area give no finding |
| a remark (design) | tied to the files it names, until anchors are built |

## Step 35. What a review watches without a structure profile, and `review brief`

| Behavior | Quote from the design |
| --- | --- |
| `azimuth review brief <requirement>` prints what the review of the Requirement watches, the questions of a round and its `Focus:` questions | prints what the review watches and what the reviewer reads and judges in a round. With `--json` it prints `review-brief-1` |
| With `--json`, `azimuth review brief` prints one `review-brief-1` document | prints what the review watches and what the reviewer reads and judges in a round. With `--json` it prints `review-brief-1` |
| The brief lists the Requirement and its Scenarios in `intent.md`, as raw text | The Requirement and its Scenarios, as raw text |
| The brief lists the Requirement's entry in `realization.md`, as raw text | Its entry in `realization.md`, as raw text |
| The brief lists the shared part of the entry's `realization.md` | The shared part of its file and of the capabilities or mechanisms above it |
| The brief lists the shared part of the `realization.md` of each capability above the Requirement's capability | The shared part of its file and of the capabilities or mechanisms above it |
| For a Requirement of a nested mechanism, the brief lists the shared part of each mechanism above it | The shared part of its file and of the capabilities or mechanisms above it |
| The brief lists the Requirement's section of `verification.md`, with its Checks, their claims, suites and `Reuse:` lines, and its `Focus:` lines | Its section of `verification.md`: its Checks with their claims, suites and `Reuse:`, and its `Focus:` |
| The brief lists each file that holds a marker of a Check of the Requirement | The marked test files of its Checks |
| A test file that holds markers only of other Requirements' Checks is not in the brief | The marked test files of its Checks |
| The brief lists the Requirements and Scenarios of each mechanism that a `Mechanism:` line of the entry names | The mechanisms that its `Mechanism:` lines name |
| For a use of a pattern, the brief lists the Scenarios and claims that the use takes from the pattern | For a use of a pattern, the Scenarios and claims that the use takes from the pattern |
| In an area with no structure profile, the brief lists under owned code the file that a `Unit: file` line names | **Where an area has no structure profile, a root may only be a file or a folder.** |
| In an area with no structure profile, the brief lists under owned code every file of the folder that a `Unit: folder` line names | **A unit may be several files.** |
| The brief lists the files that a `Unit: file` line in the shared part of a mechanism names, for each Requirement of the mechanism | and its code lines count for every Requirement of the mechanism. |
| A `Link:` or `Resource:` line puts no file into owned code | `Link:` and `Resource:` lines name what the Requirement's code relies on across components and outside the code. |
| For a `Search: text` line the brief lists the files whose lines match the expression, among the files that the glob names | which files match |
| For a `Search: lines` line the brief lists each matching line with its file | the matching lines |
| A `Search: text` line that ends with `, in cli` searches the repository of the area `cli` from its root | With it, the core searches the repository of that area from its root and keeps only the files of that area. |
| Such a search keeps only the files of the area `cli`, also where its glob matches files of another area | With it, the core searches the repository of that area from its root and keeps only the files of that area. |
| A `Search: lines` line may end with `, in <area>` too | **A text or lines search may end with `, in <area>`.** |
| A text search without `, in <area>` searches the repository that holds the model, also when the command runs in a code repository | Without it, the core searches the repository that holds the model. |
| A `Search:` line in none of the three forms is a reading error: `azimuth review brief` prints the file and the line and ends with status 2 | a `Search:` line in none of the three forms of Searches, such as `Search: ApprovePayout`. The message names the file and the line |
| `azimuth status` and `azimuth lint` stop on that line with the same message | **A reading error stops every command. A finding fails only lint and the commit lane.** |
| A search whose expression matches no line gives an empty result and no error | **A list in a printed document is always present, and it may be empty.** |
| The brief lists the four questions of the code part | **The code part of a review always asks four questions.** |
| The four questions are "Are the roots complete?", "Does the code follow each choice?", "Does the code do anything the Requirement does not ask for?" and "Does the code do what each Scenario says?" | Are the roots complete? Does the code follow each choice? Does the code do anything the Requirement does not ask for? Does the code do what each Scenario says? |
| The brief asks the fourth question also for a Requirement whose Scenarios have no Check | The fourth is asked whether or not the Scenarios have Checks, because a Check can be weak. |
| The brief lists the question of the Checks part, whether the Checks, their controls and their Challenges are adequate for the Requirement | **The Checks part asks whether the Checks, their controls and their Challenges are adequate for the Requirement.** |
| The brief lists the question of a `Focus:` line after the five questions | the question that the Requirement adds |
| With two `Focus:` lines the brief lists two questions | Two `Focus:` lines add two questions, and the review answers each. |
| A `Focus:` question is listed as well as the five questions, never in place of one | A `Focus:` line adds a question and never replaces these. |
| `azimuth review brief` takes the id of a Requirement of a mechanism | Everything said of a Requirement holds for one in a mechanism too: conditions, declarations, status, ids and lint. |
| The brief of a Requirement whose areas have no structure profile starts no graph builder and needs none | Without a structure profile, a review watches path patterns and text searches |
| On a reading error `azimuth review brief` prints the error, prints no brief and ends with status 2 | **A reading error stops every command. A finding fails only lint and the commit lane.** |

## Step 36. Owned code and the watched parts with a structure profile

| Behavior | Quote from the design |
| --- | --- |
| With a structure profile, the brief lists under owned code the unit that a `Unit:` line names, with its files | **Owned code starts from every unit a root names, except global units.** |
| A `Unit:` line that names a global unit puts that unit into no owned code | **Owned code starts from every unit a root names, except global units.** |
| A private unit that an owned unit references joins the owned code | It takes every unit those units reach by reference, never by link, except units whose role is global, shared or operation; an operation joins only when a root names it. |
| A private unit that the joined private unit references joins too | It takes every unit those units reach by reference, never by link, except units whose role is global, shared or operation; an operation joins only when a root names it. |
| A shared unit that an owned unit references stays out of the owned code, and nothing that only it references joins | It takes every unit those units reach by reference, never by link, except units whose role is global, shared or operation; an operation joins only when a root names it. |
| A global unit that an owned unit references stays out of the owned code | It takes every unit those units reach by reference, never by link, except units whose role is global, shared or operation; an operation joins only when a root names it. |
| An operation that an owned unit references stays out of the owned code | **A reference from one operation to another does not bring the other operation into the review.** |
| An operation that a `Unit:` line names is owned | an operation joins only when a root names it. |
| A private implementation of an interface member that an owned unit calls joins the owned code | **For reach, a call through an interface counts as a reference to each implementation of the called member.** |
| A private unit that two Requirements' roots reach is in the owned code of both | **A Requirement realized in several components names roots in each of them.** |
| A private unit of a library area that an owned unit references joins the owned code | **Owned code follows a reference into a library area as into any other area.** |
| A reference with `to_file` and `to_line` into a library area brings the private unit that holds that line into the owned code | A library area belongs to no component, and a reference into it is no link. |
| A private unit in an area of another component that an owned unit references joins the owned code | It takes every unit those units reach by reference, never by link, except units whose role is global, shared or operation; an operation joins only when a root names it. |
| The slice that offers a route a page calls does not join the page's owned code through the link | **A link through an address counts for planning and not for owned code.** |
| A shared EF configuration that a root's entity reaches stays out of the owned code | Owned code stops at it, as at any shared unit. |
| A unit that is a part of a file puts the whole file into the owned files | **A unit smaller than a file resolves to the whole file.** |
| A unit of several files puts each of its files into the owned files | **A unit may be several files.** |
| A `Kind:` line puts every unit of the kind into the owned code | **A `Kind:` line names every unit of the kind, now and later.** |
| A unit of the kind added after an earlier brief is in the owned code of the next brief | Each of them is a root, so a new unit of the kind joins the owned code and makes the review stale. |
| Roots in two areas are resolved, each by the structure profile of its own area | Each is resolved by the structure profile of its own area. |
| A setup group whose setup registers an owned unit joins the owned code | **A setup group joins when its setup registers an owned unit or lists an owned unit as a start task.** |
| A setup group whose setup lists an owned unit as a start task joins the owned code | **A setup group joins when its setup registers an owned unit or lists an owned unit as a start task.** |
| A setup group whose start task only calls owned code stays out of the owned code | A setup group whose start task only calls owned code does not join |
| The brief lists the apparatus with `measuring = true` that the tests of the Requirement's Checks reach | The apparatus with `measuring = true` that the tests of its Checks reach |
| Apparatus with `measuring = true` that no test of the Requirement's Checks reaches is not among the watched parts | The apparatus with `measuring = true` that the tests of its Checks reach |
| Apparatus without `measuring = true` is not among the watched parts | The apparatus with `measuring = true` |
| For a `Search: fact <name>` line the brief lists the rows of the declared fact with their columns and without their line numbers | **A graph search over a declared fact is written as a `Search:` line.** |
| For a `Resource:` line the brief lists the units that define or use the resource | **A `Resource:` line is the short form of one graph search:** the units that define or use the resource. |
| A `Resource:` line of a table that `resources` maps to `payouts-db` lists the units of `api` whose edges name that table in `payouts-db` | `area` is the area of the resource, and it is part of the resource's identity. |
| The brief lists each rule with a `reviewer_guide` over a watched unit, with its id, its `says` and its `reviewer_guide` | each rule that has a `reviewer_guide`, by its id, its `says` and its `reviewer_guide` |
| A rule with `level = "review"` over a watched unit is listed | It has `says`, `author_guide` and `reviewer_guide` and no verdict. |
| A rule without a `reviewer_guide` is not listed | each rule that has a `reviewer_guide`, by its id, its `says` and its `reviewer_guide` |
| A rule whose `applies_to` holds no watched unit is not listed | each rule that has a `reviewer_guide`, by its id, its `says` and its `reviewer_guide` |
| The brief does not print the `author_guide` of a rule | each rule that has a `reviewer_guide`, by its id, its `says` and its `reviewer_guide` |
| The brief reads the graph documents through the builders' caches, as the reading commands do | **The reading commands and lint run the graph builder, starting from its cache.** |
| While the graph builder of an area that the review watches fails, `azimuth review brief` names the structure profile and the fault and ends with status 2 | `azimuth review brief` and `azimuth review record` then stop with status 2 and name the fault, as a `structure` command does. |
| A failing builder of an area that the review does not watch does not stop the brief | **What a review watches cannot be computed while the graph builder of an area it watches fails.** |
| While the builder of an area of a component that a suite of the review's Checks starts fails, `azimuth review brief` ends with status 2, although no line and no test of the review names that area | **A review watches every area of a component that a suite of its Checks starts, besides the areas that its lines and its tests name.** |
| When the repository of an area that a `Unit:` or `Kind:` line of the review names is not read here, `azimuth review brief` ends with status 2 and names that repository | **What a review watches cannot be computed either while a repository that holds an area it watches is not read here.** |
| When the repository of an area of a component that a suite of the review's Checks starts is not read here, `azimuth review brief` ends with status 2 and names that repository | **What a review watches cannot be computed either while a repository that holds an area it watches is not read here.** |

## Step 37. Review records, current and stale

| Behavior | Quote from the design |
| --- | --- |
| `azimuth review record <requirement> --reviewer <name>` with an empty list on standard input records one round with the outcome accepted | It reads the findings as JSON on standard input, and an empty list means accepted. |
| A round with an issue on standard input records the outcome issues | Accepted, or issues |
| The round is one record of the format `review-1` | A round is a record of the format `review-1`. |
| The record is written to the outbox, and `azimuth sync` moves it into the store | **Review acts are records, written to the outbox and moved into the store by `azimuth sync`, like results.** |
| The file name of the record is the SHA-256 of its canonical bytes | **A record is a JSON file in one canonical form** |
| The record's `actor` is `this machine` and its body holds the reviewer's name | Until the server rung, `actor` is `this machine`, and the reviewer's name stands in the body. |
| The record's subject is the Requirement, by its id | a Requirement, by id |
| The record holds one digest for each part that the review watches | The review stores a digest per part. |
| Each digest of a part, and the digest of the record's subject, is written with the scheme `watch-1` | which parts a review watches, what goes into each, and how they combine |
| The record holds the digest of every file the round read | A round records the digest of every file it read. |
| The record holds the commit of the round | A round may also record the commit it was made on, as information only. |
| With `--model` and `--effort` the record holds the model and the effort beside the name | `--reviewer` gives the name, and an agent adds `--model` and `--effort`. |
| A record with a model is shown as an agent's, and one without as a person's | A record with a model is an agent's, and one without is a person's. |
| Two rounds with the same model and effort and two names are two reviewers | The name tells reviewers apart, because two reviewers of one Requirement may share a model and an effort |
| The record holds each issue with its question and its files | Each names a question and a place. |
| The record holds the answer to each `Focus:` question | The answer to each question that a `Focus:` line adds |
| `azimuth review record` refuses a round whose input gives no answer to a `Focus:` question of the Requirement, and writes no record | `azimuth review record` refuses a round whose input leaves a `Focus:` question of the Requirement without an answer. |
| The refusal ends with status 2 and names each missing question | It ends with status 2 and names each missing question. |
| A second round of the same reviewer that answers no `Focus:` question is refused too | **Every round answers every `Focus:` question.** |
| An empty list on standard input for a Requirement with a `Focus:` line is refused | **Every round answers every `Focus:` question.** |
| The record holds the lines that the reviewer added to the entry as the reviewer's own additions | The record holds them as the reviewer's own additions. |
| The reviewer lists an added line as an input entry with `kind` `addition` and the line | **The reviewer lists each added line in the input of `azimuth review record`, as `{"kind": "addition", "line": "..."}`.** |
| `azimuth review record` refuses a round whose listed addition the committed entry does not hold, and writes no record | The command refuses a round when a listed line is not in the committed entry. |
| In an area that a structure profile reads, `azimuth review record` refuses an added `Unit:` line that names a `file` or `folder` unit, and writes no record | **In an area that a structure profile reads, a reviewer may not add a `Unit:` line naming a `file` or `folder` unit.** |
| In an area that no structure profile reads, an added `Unit: file` line is recorded | In an area that no structure profile reads, a reviewer may add `file` and `folder` units. |
| `azimuth review record` refuses while a file that the review watches has an uncommitted edit, names the file and writes no record | **A round may be recorded only when nothing it watches has an uncommitted change: no file in an area that it watches, and no model file that holds a section it watches.** |
| `azimuth review record` refuses while the section of the Requirement in `intent.md` has an uncommitted edit | **A round may be recorded only when nothing it watches has an uncommitted change: no file in an area that it watches, and no model file that holds a section it watches.** |
| An uncommitted edit of a file outside every area that the review watches does not stop the round | **A round may be recorded only when nothing it watches has an uncommitted change: no file in an area that it watches, and no model file that holds a section it watches.** |
| `azimuth review record` refuses while a file in a watched area that the review does not watch has an uncommitted edit | An edit, a deletion and a new file that git does not ignore all count, also in a file that the review itself does not watch. |
| `azimuth review record` refuses while a watched file is deleted and the deletion is not committed | An edit, a deletion and a new file that git does not ignore all count |
| `azimuth review record` refuses while a watched area holds a new file that git does not ignore and that is not committed | An edit, a deletion and a new file that git does not ignore all count |
| `azimuth review record` refuses while an uncommitted edit removes the marker of a test that the review watches | The round still waits for the commit, because the file lies in an area that the review watches. |
| A Requirement whose review is required and has no round is owed with the reason `never recorded` | no round is recorded |
| After an accepted round, `azimuth status` shows the review as `current` | **A review is current while what it watches is unchanged.** |
| A Requirement whose Checks pass and whose required review is current is proven | every review it declares is current |
| A Requirement whose Checks pass and whose required review is owed is not proven | every review it declares is current |
| `azimuth status` gives no review the reason `this version records no reviews` | shows, for each Requirement, whether its review is current, and why it is owed |
| The review of a Requirement with a record has `independence` `not checked` | `independence` stands only in a review that has a record, and it is `not checked` until work records exist. |
| The review of a Requirement with no record has no `independence` | `independence` stands only in a review that has a record, and it is `not checked` until work records exist. |
| While the graph builder of an area that the review watches fails, `azimuth review record` names the fault, ends with status 2 and writes no record | `azimuth review brief` and `azimuth review record` then stop with status 2 and name the fault, as a `structure` command does. |
| When the repository of an area that the review watches is not read here, `azimuth review record` names that repository, ends with status 2 and writes no record | **What a review watches cannot be computed either while a repository that holds an area it watches is not read here.** |
| `azimuth status` shows a recorded review whose builder failed as owed with the reason `builder failed` | `azimuth status` shows the review owed with the reason `builder failed`. |
| The `detail` of that review names the area | the graph builder of an area that the review watches failed. `detail` names the area |
| A review with no round whose builder failed keeps the reason `never recorded` | the first in this table that applies |
| A recorded review whose builder failed has the reason `builder failed` and not `stale` | the first in this table that applies |
| `azimuth status` shows a recorded review that watches an area of a repository not read here as owed with the reason `not read here` | `azimuth status` shows the review owed with the reason `not read here`. |
| The `detail` of that review names the repository | a repository that holds an area that the review watches is not read here. `detail` names the repository |
| A review with no round that watches an area of a repository not read here keeps the reason `never recorded` | the first in this table that applies |
| A recorded review that watches an area of a repository not read here has the reason `not read here` and not `stale` | the first in this table that applies |
| `azimuth requirement show` names the reviewer of each recorded round, with its model and effort | The Requirement's page shows it. |
| An edit of the text of the Requirement makes the review stale | The Requirement and its Scenarios, as raw text |
| An edit of a Scenario of the Requirement makes the review stale | The Requirement and its Scenarios, as raw text |
| An edit that only changes spaces at line ends or line endings in the Requirement's text, which leaves its `text-1` digest equal, still makes the review stale | **The review watches the raw content of its model sections.** |
| An edit of a line of the entry in `realization.md` makes the review stale | A line or a choice of the entry changes |
| An edit of a choice of the entry makes the review stale | A line or a choice of the entry changes |
| An edit of a choice in the shared part of a capability's `realization.md` makes stale the review of every Requirement under that capability | **A changed choice makes stale the review of every Requirement it applies to,** |
| An edit of the shared part of a capability above makes the review stale | A choice or another line in it changes |
| An edit of a file of the owned code makes the review stale | A unit of the owned code changes, or a unit joins or leaves it |
| A unit that joins the owned code makes the review stale | A unit of the owned code changes, or a unit joins or leaves it |
| A new unit of the kind that a `Kind:` line names makes the review stale | Each of them is a root, so a new unit of the kind joins the owned code and makes the review stale. |
| An edit of a Scenario of a mechanism that a `Mechanism:` line names makes the review stale | A Requirement or Scenario of such a mechanism changes |
| An edit of a file of a mechanism's code leaves stale no review of a Requirement that names the mechanism | A Requirement that uses a mechanism names it with `Mechanism:`, and its review stays current when the mechanism's code changes. |
| A unit that starts to use the resource of a `Resource:` line makes the review stale | When a unit starts or stops defining or using the resource, the review goes stale. |
| An edit inside a unit that already uses the resource keeps the review current | it watches which units are in its result, not what they contain. |
| A new file that a text search matches makes the review stale | The result of a search changes |
| An edit of a file that a text search already matched, after which it still matches, keeps the review current | which files match |
| An edit of a line that a lines search matches makes the review stale | The result of a search changes |
| An edit of another line of a file that a lines search reads keeps the review current | An edit of another line of the file then keeps the review current. |
| A row of a graph search that changes a column makes the review stale | The result of a search changes |
| A row of a graph search that only moves to another line keeps the review current | so a row that only moves changes nothing. |
| An edit of a marked test file of a Check of the Requirement makes the review stale | A marked test file changes |
| An edit of apparatus with `measuring = true` that the Checks' tests reach makes the review stale | Such apparatus changes |
| An edit of the claim of a Check of the Requirement makes the review stale | Its section of `verification.md`: its Checks with their claims, suites and `Reuse:`, and its `Focus:` |
| An edit of a `Suite:`, `Reuse:` or `Focus:` line of the Requirement's section makes the review stale | Its section of `verification.md`: its Checks with their claims, suites and `Reuse:`, and its `Focus:` |
| An edit of a file that the review does not watch keeps the review current, also when the reviewer opened it | What a review watches does not depend on which files its reviewer opened. |
| An edit of the `author_guide` or the `reviewer_guide` of a rule keeps every review current | An edit of the `author_guide` or the `reviewer_guide` of a rule makes no review stale. |
| A revert of an edit makes a stale review current again | Equal digests mean the review is current, on any branch and after any revert. |
| A stale review whose Check has failed on these inputs has the reason `stale, Checks failing` | a watched file or section changed, and a Check of the Requirement has failed on these inputs |
| A stale review whose Checks have not failed on these inputs has the reason `stale` | a watched file or section changed, and no Check of the Requirement has failed on these inputs |
| The `detail` of a stale review names the part that changed | A stale review names the part that changed |
| A Check that fails while no watched file changed leaves the review current | A Check that fails while no watched file changed leaves the review current. |
| An edit of a watched file makes the review stale while every Check of the Requirement still passes | **Any edit to a file a review watches makes the review stale, whatever its Checks say.** |
| A round in another worktree of the same commit counts after `azimuth sync`, and the review there is current | Equal digests mean the review is current, on any branch and after any revert. |

| Replaces | In |
| --- | --- |
| For a Requirement that declares a review it shows that review as owed, with the reason "this version records no reviews" | `1.md` |
| The `reason` of an owed review is exactly `this version records no reviews` | `alpha-14-names.md` |
| The reason for that pattern says "this version records no reviews" | `alpha-14-names.md` |
| In `status-2`, `review` holds a `state` of `not reviewed` or `owed`, with a `reason` when owed | `alpha-14-names.md` |
| `status-2` prints no `independence`, because no review has a record in this version | `alpha-14-names.md` |

## Step 38. Findings, rounds, the round limit, several reviewers, `reopen` and `dismiss`

| Behavior | Quote from the design |
| --- | --- |
| A round with one issue leaves the review owed with the reason `open findings` | the last round of a reviewer left an open finding |
| An issue names the files it is about | **A finding is tied to the files it is about.** |
| An issue may name a rule id | A finding may name a rule id. |
| The issues of one round are numbered from 1 in its one record | A review record with several issues is one statement by one reviewer about one content, so it is one record, and its issues are numbered. |
| An issue is named by the digest of its record and its number, such as `9f3a#1` | An issue is named by the digest of its record and its number, such as `9f3a#1`. |
| A round with only a remark is accepted, and the review is current | A remark never holds a review open. |
| A remark is numbered with the issues of its record and marked as a remark | A remark is a part of the review record like an issue, numbered with the issues and marked as a remark. |
| A remark names the files it is about, and the record holds them | **Until anchors are built, a remark is tied to the files it names.** |
| `azimuth review record` takes a remark that names files and no anchor | **Until anchors are built, a remark is tied to the files it names.** |
| A later round of the same reviewer whose input holds `{"kind": "fixed", "issue": "9f3a#1"}`, with nothing new, makes the review current | **A round marks an issue fixed with the input entry `{"kind": "fixed", "issue": "9f3a#1"}`.** |
| The record stores the name of the fixed issue under `fixed` | The record stores the name of the issue under `fixed`. |
| `azimuth review record` refuses a round that marks another reviewer's issue fixed, and writes no record | A reviewer may fix only issues that they raised, and `azimuth review record` refuses a round that fixes another reviewer's issue. |
| An issue that no record gives an outcome stays open after an edit makes the review stale | An issue belongs to the Requirement, not to a digest |
| An issue of the first round stays open after a second round of the same reviewer that neither fixes nor withdraws it | and "open" means that no record gives it an outcome. |
| `review brief --reviewer <name>` for a later round lists the files that changed since that reviewer's round before | **With `--reviewer <name>`, the round before and the open findings are that reviewer's own.** |
| It lists the files of that reviewer's open issues, also when they did not change | It also lists the files that changed since the round before and the files of open findings. |
| It lists only the rules over units that changed since the round before | In a later round it lists only the rules over units that changed since the round before. |
| A file that did not change and holds no open issue is not among the files the later round reads | A later round reads the files that changed since the round before and the files of open findings. |
| An issue of a later round in a file that the round did not read is recorded as late and does not hold the review open | A bug that an earlier round missed in a file that did not change does not hold the review open. |
| `review brief` without `--reviewer` lists every watched file to read, as for a first round | Without `--reviewer`, the brief is a first round: it lists everything the review watches. |
| `review brief --reviewer <name>` never lists a file for another reviewer's open issue | The brief for `--reviewer reviewer-2` does not list it, unless it changed since that reviewer's round. |
| `azimuth review record` refuses a fourth round of one reviewer in one count and writes no record | It refuses while an area or a model file that the review watches has an uncommitted change, and after the round limit |
| After a third round that leaves an open issue, the review is owed with the reason `round limit reached, a person decides` | a reviewer has recorded the round limit, three by default, and the last round left an open finding. |
| A third round that leaves no open issue makes the review current | a reviewer has recorded the round limit, three by default, and the last round left an open finding. |
| After a round that leaves no open issue, the next round of that reviewer is round 1 of a new count | **The count of a reviewer's rounds starts again after `azimuth review reopen` and after a round of that reviewer that leaves no open finding.** |
| A reviewer whose third round left nothing open records a round again after a later edit | That round closes the loop, and the next change opens a new one. |
| After `reopen`, the next round of a reviewer is round 1 of a new count | **The count of a reviewer's rounds starts again after `azimuth review reopen` and after a round of that reviewer that leaves no open finding.** |
| `azimuth review reopen <requirement> --reason <text>` records one `reopen-1` with the reason | a reopened review is a `reopen-1`; each holds its reason. |
| After `reopen`, a reviewer stopped by the round limit may record a round again | `azimuth review reopen` starts a new count |
| `reopen` of a current review makes it owed, so that its reviewers record another round | opens a current review, or one that the round limit stopped, again, so that its reviewers record another round. |
| After `reopen`, `azimuth status` shows the review owed with the reason `reopened` | a person reopened the review, and no reviewer has recorded a round since. `detail` holds the text of `--reason` |
| The `detail` of that review is the text of `--reason` | a person reopened the review, and no reviewer has recorded a round since. `detail` holds the text of `--reason` |
| A reopened review whose watched file then changes has the reason `stale` | the first in this table that applies |
| After the next accepted round, the reason `reopened` is gone | a person reopened the review, and no reviewer has recorded a round since |
| `azimuth review dismiss <issue> --reviewer <name> --reason <text>` records one `withdrawal-1` for the open issue | A withdrawn issue is a `withdrawal-1` |
| After `dismiss` of its only open issue, the review is current | records an outcome without a fix for one open issue: withdrawn, by the reviewer who raised it, with the reason. It refuses another reviewer. |
| `dismiss` with the name of another reviewer is refused, and nothing is recorded | records an outcome without a fix for one open issue: withdrawn, by the reviewer who raised it, with the reason. It refuses another reviewer. |
| `dismiss` of an issue that already has an outcome, or of an unknown issue, is refused | records an outcome without a fix for one open issue: withdrawn, by the reviewer who raised it, with the reason. It refuses another reviewer. |
| No command records an overrule or a deferral, and a kept issue stays open in `azimuth status` | On the core rung a kept issue stays open in the status, and the person's merge stands for the ruling. |
| With `Review: required, 2 reviewers` and one reviewer's accepted round, the review is owed with the reason `waits for more reviewers` | the review asks for `<n> reviewers`, and fewer than n have recorded a round |
| The `detail` of that review says how many of the reviewers have recorded a round | the review asks for `<n> reviewers`, and fewer than n have recorded a round |
| Two rounds under one name count as one reviewer | The name tells reviewers apart, because two reviewers of one Requirement may share a model and an effort |
| With two reviewers, the review is current only when the last round of each leaves no open issue | The review closes when the last round of every reviewer leaves no open findings. |
| A second reviewer's accepted round leaves the first reviewer's issue open | a second review cannot erase what the first one found |
| The first round of each of two reviewers reads the same files | In the first round, all of them read the same files. |
| A use whose pattern asks for 2 reviewers waits for two reviewers | The review of such a use still asks for the pattern's count, here two reviewers. |

## Step 39. Reviews of patterns

| Behavior | Quote from the design |
| --- | --- |
| `azimuth review brief` takes the id of a pattern's Requirement | `azimuth review brief` and `azimuth review record` take the id of the pattern's Requirement. |
| `azimuth review record` takes the id of a pattern's Requirement and records a `review-1` round for it | **A pattern's own review has records like a Requirement's.** |
| The brief of a pattern's Requirement lists the pattern's `intent.md`, its entry in `realization.md` and its section of `verification.md` | **A pattern's own review has records like a Requirement's.** |
| After an accepted round, `azimuth status` shows the pattern's review as current and no longer names the pattern | A pattern with nothing owed is not named |
| A pattern whose required review has no round is named by `azimuth status` with its review owed and the reason `never recorded` | It shows its approval, its review and the state of each use. |
| An edit of a root of the pattern's realization makes the pattern's own review stale | the pattern's own review. The reviews of the uses do not go stale |
| An edit of a choice of the pattern's realization makes the pattern's own review stale | the pattern's own review. The reviews of the uses do not go stale |
| Neither edit makes the review of a use stale | the pattern's own review. The reviews of the uses do not go stale |
| An edit of a Scenario of the pattern makes the review of every use stale | the review of every use. Its Checks are not owed for it |
| An edit of a claim of the pattern makes the review of every use stale | the Checks under it in every use that take it, because a Check's claim is part of its fingerprint, and the review of every use |
| An edit of a claim of the pattern makes stale the review of a use whose Check under it has prose of its own | A claim, where a use's Check has prose of its own |
| An edit of a use's own entry in `realization.md` makes that use's review stale and leaves the pattern's review current | Its entry in `realization.md`, as raw text |

## Step 40. Review marks in status

| Behavior | Quote from the design |
| --- | --- |
| When the review of a mechanism's Requirement is stale, `azimuth status` marks the evidence of each Requirement that names the mechanism with "its mechanism's review is stale" | When the mechanism's own review is stale, the evidence of every Requirement that names the mechanism carries the mark "its mechanism's review is stale". |
| `azimuth requirement show` prints that mark for such a Requirement | When the mechanism's own review is stale, the evidence of every Requirement that names the mechanism carries the mark "its mechanism's review is stale". |
| The mark changes neither the state of the Requirement nor that of its own review | The mark does not change status, and the Requirement's own review stays current. |
| A Requirement that names a mechanism whose review is current carries no mark | When the mechanism's own review is stale, the evidence of every Requirement that names the mechanism carries the mark "its mechanism's review is stale". |
| An edit of apparatus without `measuring = true` that the Checks' tests reach keeps the review current and shows a note next to it | Apparatus without `measuring = true` changed |
| The note reads "apparatus changed since the review" | The review is stale, or apparatus changed since the review. |
| An edit of apparatus that the Checks' tests do not reach shows no note | Two more things can happen to a review that do not make it stale. |
| In a project with no structure profile, a review whose entry has a `Search: text` line carries the weak note in `azimuth status` | A review is cross-cutting when its entry has a `Search: text` or `Search: lines` line and no structure profile reads the areas it watches. |
| A review whose entry has a `Search: lines` line carries the weak note too | A review is cross-cutting when its entry has a `Search: text` or `Search: lines` line and no structure profile reads the areas it watches. |
| A review with a text search whose watched areas a structure profile reads carries no weak note | A review is cross-cutting when its entry has a `Search: text` or `Search: lines` line and no structure profile reads the areas it watches. |
| A review with no text or lines search carries no weak note | status marks cross-cutting reviews as weak |
| With a structure profile, `azimuth status` lists each unit of shared code that no review watches | `azimuth status` lists the units of shared code that no review watches. |
| A shared unit that a `Unit:` line of a Requirement whose review is required names is not listed | **Shared code is watched by its own Requirement, through the roots of that Requirement, or by a `Unit:` line of a Requirement that cares about it.** |
| A shared unit that a mechanism's realization names as a root is not listed | **Shared code is watched by its own Requirement, through the roots of that Requirement, or by a `Unit:` line of a Requirement that cares about it.** |
| Without a structure profile, `azimuth status` lists no unwatched shared code | **Shared code is watched by its own Requirement, through the roots of that Requirement, or by a `Unit:` line of a Requirement that cares about it.** |

## Step 41. Lint against the graph

| Behavior | Quote from the design |
| --- | --- |
| In an area that a structure profile reads, a `Unit:` line that names a unit of the profile gives no finding | A `Unit:` line that names a structure unit |
| In an area that a structure profile reads, a `Kind:` line that names a kind of the profile gives no finding | A `Kind:` line that names every unit of a structure kind, derived from code. New units enter by themselves |
| `azimuth lint` reports a `Unit:` line that names no unit of the area's structure profile | **A name that matches nothing is a lint finding.** |
| `azimuth lint` reports a `Kind:` line that names no kind of the area's structure profile | **A name that matches nothing is a lint finding.** |
| A `Kind:` line on a kind that the profile declares and that has no units yet gives no finding | **A `Kind:` line names every unit of the kind, now and later.** |
| The finding for a root that matches nothing compares `realization.md` with the structure profile's units | `realization.md` with the structure profile's units |
| In an area that a structure profile reads, `azimuth lint` reports a `Unit: file` line for a file that a kind claims | **In an area that a structure profile reads, a `file` or `folder` unit is a finding of lint, unless no kind of the structure profile claims that file.** |
| The message of that finding names the unit to write, such as `slice Payouts/ApprovePayout, in api` | The finding names the unit to write instead. |
| A `Unit: file` line for a file that no kind claims gives no such finding | **In an area that a structure profile reads, a `file` or `folder` unit is a finding of lint, unless no kind of the structure profile claims that file.** |
| A `Unit: folder` line for a folder whose files a kind claims is a finding that names their units | A `file` or `folder` unit, in an area that a structure profile reads, for a file that a kind of the structure profile claims |
| `azimuth lint` reports a Requirement whose Checks' API tests enter `api` and whose roots stand only in `website` | Lint reports a Requirement that names roots and whose Checks' tests enter a component where it names none. |
| A test enters the component that its own needs name | A test enters the component its own needs name: an API test enters `api`, a browser test enters `website`. |
| A test with no needs enters the component of the units it references directly | A test with no needs enters the component of the units it references directly. |
| A component that the tests reach only through a page's call is not reported | A component that the tests reach only further along, through a page's call, is not reported |
| A Requirement that names no roots gives no finding about components | Lint reports a Requirement that names roots and whose Checks' tests enter a component where it names none. |
| A root in a library area counts as a root in each component that reaches it, so it gives no finding for `api` when `api` reaches it | **A root in a library area counts as a root in each component that reaches it.** |
| A test with no needs of a suite of a library area enters no component | A test of a suite of a library area that has no needs enters no component. |
| A test with needs of a suite of a library area enters the component that its needs name | A test with needs enters the component that its needs name, as any test does. |
| `azimuth lint` reports a root that no Check of the Requirement depends on | The Checks never run the code said to realize it |
| `azimuth lint` reports an operation that the Requirement's Checks depend on and that is not a root | A root is probably missing |
| A test's own need that meets the offer of an operation makes the Checks depend on that operation | **The operations that a Requirement's Checks depend on are those whose offers the tests' own needs meet, and those that the tests reference directly.** |
| An operation that a test references directly is one that the Checks depend on | **The operations that a Requirement's Checks depend on are those whose offers the tests' own needs meet, and those that the tests reference directly.** |
| An operation that only a seeding helper of the tests reaches gives no finding | An operation that only apparatus reaches is not counted. |
| A root that only apparatus of the tests reaches is depended on, so it gives no finding | **A root counts as depended on when it is anywhere in the code part of a Check of the Requirement.** |
| A `Kind:` root counts as depended on when any unit of its kind is in the code part of a Check | A `Kind:` root counts when any unit of its kind is there. |
| A `Kind:` root none of whose units is in the code part of any Check is reported | A `Kind:` root counts when any unit of its kind is there. |
| A Requirement with no Check gives neither finding | **Without Checks a missing root has no mechanical guard.** |
| `azimuth lint` reports a `Link:` line that no link of the graph matches | Lint holds it against the graph where a structure profile reads the area. |
| A `Link:` line matches a link of the same kind, from component, to component and address | A need meets an offer when the kind, the component and the address are the same. |
| A `Link:` line whose address holds `{id}` matches the link of the offer with that parameter | A parameter in the offer's path, such as `{id}`, stands for any one segment of the need's path. |
| A `Link:` line whose from end names a side matches only a link whose need stands in a unit of that side | A link end takes the side of the unit it comes from. |
| A `Link:` line matches the `link` row of a need in a library area by the component that reaches the need's unit | **A need in a library area gives one `link` row for each component that reaches its unit.** |
| A `Link:` line matches a link whose finder has no `guarded_by` | Lint still matches the links of such a finder. |
| A `Link:` line of a published kind with no finder of that kind gives no finding | Where a published kind has no finder, lint leaves a `Link:` line of that kind to the reviewer. |
| A `Link:` line of a published kind that a finder of the profile reads is held against the graph | A `Link:` or `Resource:` line that names no real link or resource, where a structure profile reads the area and, for a published link kind, has a finder of that kind |
| `azimuth lint` reports a `Resource:` line that no `resource` row names | lint checks that they name real links and resources |
| A `Resource:` line matches a `resource` row of the same kind, name and area | `area` is the area of the resource, and it is part of the resource's identity. |
| `Resource: table payouts, in payouts-db` is held against the `resource` rows of `api`, whose `resources` maps `table` to `payouts-db` | A `Resource:` line is also held where a structure profile reads an area whose `resources` maps the line's kind to the line's area |
| Such a line that no row names is reported | A `Resource:` line is also held where a structure profile reads an area whose `resources` maps the line's kind to the line's area |
| While the builder of `api` reports a table name that it could not read, no `Resource: table` line in `payouts-db` gives a finding | When the builder of an area whose `resources` maps a kind reports a name of that kind that it could not read, the `Resource:` lines of that kind and of the mapped area give no finding. |
| An unread table name leaves a `Resource: setting` line of `api` judged | When the builder of an area whose `resources` maps a kind reports a name of that kind that it could not read, the `Resource:` lines of that kind and of the mapped area give no finding. |
| `azimuth lint` reports a `Mechanism:` line whose entry's owned code reaches no unit that the mechanism's realization names | **A `Mechanism:` line is borne out when the entry's owned code reaches a unit that the mechanism's realization names.** |
| A `Mechanism:` line is borne out when the owned code references a unit that the mechanism names | It reaches it by a reference, by a link, or because the unit is global code of the same component. |
| A `Mechanism:` line is borne out when the owned code reaches a unit that the mechanism names by a link | It reaches it by a reference, by a link, or because the unit is global code of the same component. |
| A `Mechanism:` line is borne out when the unit that the mechanism names is global code of the owned code's component | It reaches it by a reference, by a link, or because the unit is global code of the same component. |
| A unit that the mechanism names as global code of a library area bears out the line for each component that reaches the library | Global code of a library area counts as global code of each component that reaches the library. |
| A `Mechanism:` line in a mechanism's shared part is held against the owned code of that shared part | Where a structure profile exists, lint holds each line against the graph. |
| Each finding of this step makes `azimuth lint` end with status 1 | **A reading error stops every command. A finding fails only lint and the commit lane.** |
