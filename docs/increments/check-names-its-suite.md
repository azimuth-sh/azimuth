# A Check names its suite: behaviors

A row is of one of two kinds. A row of behavior is one observable fact, and a test shows it. A row of prose says what a text tells its reader; its section begins with the words "Rows of prose", and no test reads the words of the text for it. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built, so each such point is a question at the end and has no row.

This list is built after the list of the first increment (`1.md`), whose declaration of a Check and whose lint finding for a Check marked in two suites this increment changes, and after the list of projects of several repositories, whose "not read here" it relies on. The two rows of `1.md` already quote the new sentences. The finding for a Check marked in two suites is replaced by a wider one. A marker in any suite other than the one `Suite:` names is a finding, and a Check marked in two suites has at least one such marker, so the earlier finding is the same finding in a case. A test of this rung shows each row on the sample repository, with the invented payouts product in the examples: a Check `instant-payout-over-the-limit-is-refused` with `Suite: api-tests`, and a second suite `api-image`.

Status of this list: not yet read by a person.

## `Suite:` in `verification.md`

| Behavior | Quote from the design |
| --- | --- |
| A Check's `Suite:` line is read and names the suite that holds its tests | **`Suite:` names the suite that holds the Check's tests.** |
| `Suite:` stands on its own line under the Check, in the form `Suite: <name>` | It is required, on its own line under the Check: `Suite: <name>`, where the name is a suite of the project file. |
| The declaration of a Check is read as its id, its claim, `Suite:`, and `Reuse:` when present | The declaration is the id, the claim, `Suite:`, and `Reuse:` when present. |
| `Suite:` is one of the declaration words that read the same wherever they stand under the Check, before or after the claim or `Reuse:` | `Context:`, `Realization:`, `Verification:`, `Reuse:` and `Suite:` all read the same way. |
| A Check whose suite lives in a repository that is not read here is placed by its `Suite:`, with no checkout of that repository | A Check names its suite so that lint, status and a reader know where its evidence comes from without reading a test, also when its tests live in a checkout that is not read here. |
| The Check's suite gives its area, and the area its repository | **One chain.** A Check belongs to one suite. A suite belongs to one area. An area belongs to one repository. |
| A Check whose suite is in another repository's area is listed as living there | A Check of another area is listed as living there. |
| Status prints "not read here" beside a Check whose suite is in a repository with no entry | status prints "not read here" beside each such Check |

## Reading errors

| Behavior | Quote from the design |
| --- | --- |
| A Check with no `Suite:` line is a reading error | A Check with no `Suite:` line, or with two. |
| A Check with two `Suite:` lines is a reading error | A Check with no `Suite:` line, or with two. |
| A `Suite:` that names no suite of the project file is a reading error | A `Suite:` that names no suite of the project file |
| A `Suite:` under a Requirement in `specification.md` is a reading error | **A declaration that stands where it has no meaning is a reading error.** |
| A `Suite:` under a Scenario in `specification.md` is a reading error | **A declaration that stands where it has no meaning is a reading error.** |
| A `Suite:` under a Scenario heading in `verification.md`, outside any Check, is a reading error | **A declaration that stands where it has no meaning is a reading error.** |
| The message for a misplaced `Suite:` names the file and the place where the line belongs | The message names the file and the place where the line belongs. |
| When a Check with no `Suite:` has markers in exactly one suite, the message names that suite | When a Check with no `Suite:` has markers in exactly one suite, the message names that suite, so the line can be written from the message. |
| For a Check with no `Suite:` whose markers are in no suite, the message says the Check has no marked test | With markers in no suite, the message says the Check has no marked test. |
| For a Check with no `Suite:` whose markers are in several suites, the message names each of them | With markers in several, it names each of them. |
| A reading error about `Suite:` has the same words in every command | Every command reads the model through the same reader, so a reading error has the same words everywhere. |
| On such a reading error, `azimuth run`, `azimuth check run` and the reading commands do nothing else | print the same message, do nothing else, end with failure |
| On such a reading error, commands end with status 2 | a reading error, a wrong argument, `azimuth run` under a CLI version other than the pinned one, a missing common ancestor |

## Lint

| Behavior | Quote from the design |
| --- | --- |
| Lint reports a marker of a Check in a suite other than the one its `Suite:` names | A marker of the Check in any other suite is a lint finding, and the message names both suites. |
| The message of that finding names both suites | A marker of the Check in any other suite is a lint finding, and the message names both suites. |
| A Check marked in its own suite and in a second suite gets that finding for the second | A Check belongs to exactly one suite, the one its `Suite:` names. |
| A marker of a Check in the suite its `Suite:` names is not a finding | A Check belongs to exactly one suite, the one its `Suite:` names. |
| A Check whose markers all stand in another suite is also reported by lint as having no marked test | A marker in another suite is not its test, so lint also reports the Check as having no marked test. |
| A line that nearly spells `Suite:` is a lint finding | a line that nearly spells a declaration word |
| A Check with no marked test is a lint finding | A Check with no marked test |
| A finding of this kind fails lint | A finding fails only lint and the commit lane. |
| A finding of this kind does not stop the reading commands | work. The affected Check is shown with the state it has |

## Status and the commit lane

| Behavior | Quote from the design |
| --- | --- |
| A Check with no marked test in its suite is owed | A Check with no marked test in its suite is owed, and status names that suite. |
| Status names the suite of such a Check | A Check with no marked test in its suite is owed, and status names that suite. |
| A Check marked only in another suite is owed, and status names its own suite | A Check with no marked test in its suite is owed, and status names that suite. |
| The commit lane owes a Check with no marked test, with the reason `no result` | A Check with no marked test is owed with the reason `no result`. |

## The project file: `about`

| Behavior | Quote from the design |
| --- | --- |
| `about` is an optional key of a `[[suite]]` | Optionally `marker_key` and `about` |
| A suite with no `about` is read as it was before | Optionally `marker_key` and `about` |
| `about` is prose on what holds for every test of the suite | **A suite may say in `about` what holds for every test in it.** |
| `azimuth check show` prints `about` above the claim of each Check of the suite | `azimuth check show` prints `about` above the claim of each Check of the suite. |
| A suite with no `about` prints nothing above the claim in `azimuth check show` | A suite with no `about` prints nothing there. |
| An `about` that is not a string is a reading error | A field of a `[[suite]]` of the wrong TOML type, including `about` other than a string |
| An unknown key in a `[[suite]]` is a reading error | an unknown key in the project file |
| A change to `about` is class D | `about` is part of the project file, so a change to it is class D |

## `azimuth change diff`

| Behavior | Quote from the design |
| --- | --- |
| A Check that moves to another suite is named with both suites | `azimuth change diff` names it with both suites |
| A Check that moves to another suite is not an entry of `rigor_lowered` in `change-1` | In `change-1`, `rigor_lowered` is a list with one entry for each removed declaration. |
| `change-1` lists a Check whose `Suite:` line changed as changed | A Check | its claim, its Requirement, its Scenario, its `Suite:` line or its `Reuse:` line changed |
| `change-1` holds `suites_moved` | Then `markers_removed`, `not_compared`, `rigor_lowered` and `suites_moved` |
| Each entry of `suites_moved` holds `check`, `from` and `to` | `suites_moved` is a list whose entries hold `check`, `from` and `to`. |
| A change with no move has an empty `suites_moved` | With nothing to show, the text is one line and the document says class `A` with empty lists |

## Rows of prose: the skill `azimuth-change`

Rows of prose: a person reads the text, and one test compares the whole text with what that person accepted.

| Behavior | Quote from the design |
| --- | --- |
| The skill tells the agent to write the Check's suite on its own line, `Suite: <name>` | It is required, on its own line under the Check: `Suite: <name>`, where the name is a suite of the project file. |
| The skill tells the agent that the claim does not describe the suite | The claim says through which door its tests look and does not describe the suite. |
| The skill keeps its rule that evidence from another suite is another Check under the same Scenario | Evidence from two suites means two Checks under one Scenario. |

## Questions

None remain. The maintainer answered those the design had no words for: a suite move is class C, because `verification.md` is class C, so no class follows from the move alone; `about` is not added to `check-1`; a Check whose suite is in a repository not read here reads fine and is placed by its `Suite:`; a marker of another repository is seen only by `lint --all`.
