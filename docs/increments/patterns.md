# Patterns: behaviors

A row is one observable fact, and a test shows it. This list has no rows of prose. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built, so each such point is a question at the end and has no row. This list is built after the list of projects of several repositories (`several-repositories.md`), as the design orders it, and after the lists of the earlier rungs, whose reader, lint, status, fingerprint and change diff it extends. A test of this rung shows each row on the sample repository through the CLI: the output of lint and its exit status, `azimuth status`, `azimuth requirement show`, `azimuth check show`, `azimuth change diff` and `azimuth run`. It never uses another project's names or paths. The examples use the invented payouts product: a pattern `rate-limiting`, and two modules that use it, one for payout creation and one for balance reads.

Several sentences of the design are not rows. What a pattern change owes to reviews, and every sentence that says a Realization Review or a Verification Review of a pattern or of a use goes stale or is owed, wait for increment 4, because nothing records a review before it. A pattern's own approval waits for the server, as every approval does. The sentence that the use's wiring is a root, so that removing the line that applies the shared mechanism makes the use's review stale, is of this kind. The rule that a value stands in a Requirement only when somebody outside relies on it is a rule of writing, and no command enforces it. The sentences on the README of a pattern, on "every use takes the whole pattern", on the pattern that split in two, and on the `Open:` line about a pattern of several Requirements say how to write or how to cut a pattern. No command reads them, and the `Open:` line says that nothing has needed it yet. Copying a published pattern, and the rule that content is copied and never pinned, describe what a team does by hand, since no command copies a pattern. The cost lines state risks, and no test shows a risk. The row of the ladder "Before 3: patterns" and the paragraph that orders the rung only order the work, apart from the one sentence of that paragraph about the Checks that a pattern change makes owed. Where the design does not say what a command does, the point is a question at the end and has no row.

Status of this list: drafted, not yet read by a person.

## The folder and the name of a pattern

| Behavior | Quote from the design |
| --- | --- |
| A folder under `azimuth/patterns/` is a pattern | A pattern is a folder under `azimuth/patterns/`. |
| A pattern's folder holds `specification.md`, `verification.md` and `realization.md`, like a module | It holds the three files of a module and may hold a `README.md`. |
| A pattern's folder may hold a `README.md`, and the folder is still read | It holds the three files of a module and may hold a `README.md`. |
| A pattern in a folder nested under another folder under `azimuth/patterns/` is found | Folders may nest, and they only organize. |
| A pattern's name is its last folder name | A pattern's name is its last folder name and is unique in the project |
| Moving a pattern's folder to another place under `azimuth/patterns/` renames nothing | so moving a folder renames nothing, as with a Requirement id. |
| Two patterns with one name are a lint finding | Two patterns with one name |
| That finding compares the folders of `azimuth/patterns/` alone | The folders of `azimuth/patterns/` alone |
| A pattern's `specification.md` holds its terms, then one Requirement with its Scenarios | its terms, then one Requirement with its Scenarios |
| A pattern's `verification.md` holds the headings again and, under each Scenario heading, its claim as plain prose | the headings again, and under each Scenario heading its claim as plain prose, with no Check id and no suite |
| A pattern's `realization.md` holds the Requirement heading, its roots and its decisions | the Requirement heading, its roots and its decisions |
| A pattern has no evidence of its own | A pattern has no evidence of its own: each module that uses it proves it through its own Checks. |

## `Term:` and the declaration words

| Behavior | Quote from the design |
| --- | --- |
| In a pattern, a line `Term: <word>. <definition>` names something a use fills in | A line `Term: <word>. <definition>` names something a use fills in. |
| `Term` is a declaration word in a pattern | In a pattern, `Term` is one as well, and its lines stand at the top of `specification.md`, above the first heading. |
| The `Term:` lines of a pattern stand at the top of its `specification.md`, above the first heading | its lines stand at the top of `specification.md`, above the first heading. |
| A line in a pattern whose first word is one or two letters away from `Term` is a lint finding | a line whose first word is one or two letters away from a declaration word is a lint finding |
| `Pattern` is a declaration word | The declaration words are `Context`, `Realization`, `Verification`, `Reuse` and `Pattern`. |
| A line in a model file whose first word is one or two letters away from `Pattern` is a lint finding | a line whose first word is one or two letters away from a declaration word is a lint finding |
| In a module, a `Term:` line stays prose | In a module a term stays prose until approvals exist. |
| In a module, lint reads a `Term:` line as prose and knows no `Term` | Lint reads it as prose and knows no `Term`. |
| In a module, a `Term:` line draws no near-miss finding | a line that starts with any word other than a declaration word, and a colon, is prose |

## A use

| Behavior | Quote from the design |
| --- | --- |
| A Requirement in a module with a `Pattern: <name>` line is a use of that pattern | A use is a Requirement in a module that names a pattern. |
| A use is read as `Pattern: <name>`, one line per term as `- <term>: <what it is here>`, then its own prose, declarations and Scenarios | Under its heading stand `Pattern: <name>`, one line per term of the pattern as `- <term>: <what it is here>`, then the use's own prose, its declarations and its own Scenarios. |
| A `Pattern:` that names no pattern is a lint finding | A `Pattern:` that names no pattern |
| That finding compares the use with the folders of `azimuth/patterns/` | The use with the folders of `azimuth/patterns/` |
| A term of the pattern that a use leaves unfilled is a lint finding | A term of the pattern that a use leaves unfilled, or a use's filling for a term the pattern does not have |
| A use's filling for a term the pattern does not have is a lint finding | A term of the pattern that a use leaves unfilled, or a use's filling for a term the pattern does not have |
| Those findings compare the use's fillings with the pattern's `Term:` lines | The use's fillings with the pattern's `Term:` lines |
| A use may add prose of its own | It may add prose and Scenarios. |
| A use may add Scenarios of its own | It may add prose and Scenarios. |
| A Scenario of a use with the id of one of its pattern's Scenarios is a lint finding | A Scenario of a use with the id of one of its pattern's Scenarios |
| That finding compares the use with its pattern | The use with its pattern |
| Each Scenario of the pattern gets a Check of the use's own, with its own id and its own `Suite:` | **Each Scenario of the pattern gets a Check of the use's own,** with its own id and its own `Suite:`. |
| A Check of a use under a Scenario of the pattern is declared in the use's `verification.md` under that Scenario's heading | #### Scenario: request-at-the-limit-is-served |
| A heading in a use's `verification.md` that its assembled Requirement does not have is a lint finding | A heading in a use's `verification.md` that its assembled Requirement does not have |
| That finding compares the use's `verification.md` with the pattern and the use | The use's `verification.md` with the pattern and the use |
| A marker names the id of the use's Check, so a module that becomes a use moves no test | Markers name the use's Check ids, so a module that becomes a use moves no test. |

## The Checks of a use and their claims

| Behavior | Quote from the design |
| --- | --- |
| A Check of a use with no prose takes the pattern's claim | A Check with no prose takes the pattern's claim. |
| A Check of a use with prose claims its prose | A Check with prose claims its prose. |
| `azimuth check show` for a Check with no prose names the pattern whose claim it takes | for a Check with no prose, names the pattern whose claim it takes |
| `azimuth check show` for a Check with prose of its own names no pattern as the source of its claim | for a Check with no prose, names the pattern whose claim it takes |
| `azimuth run` runs the Checks of a use that stand under the Scenarios it takes from its pattern | Lint, run, status and the views read that one Requirement. |
| A Scenario of the pattern's, never given a Check by a use, is a gap and not a lint finding | A Scenario with no Check is not a lint finding. |

## The assembled Requirement

| Behavior | Quote from the design |
| --- | --- |
| `azimuth requirement show` for a use prints the pattern's statement and Scenarios, each term followed by the use's filling, then the use's own prose and Scenarios, then the use's Checks | **The core assembles each use into one Requirement:** the pattern's statement and Scenarios, each term followed by the use's filling, then the use's own prose and Scenarios, then the use's Checks. |
| `azimuth requirement show` for a use prints the assembled text with every Scenario and the Checks under each | for a use, prints the assembled text: the pattern's statement with each term followed by its filling, the use's own prose, every Scenario, and the Checks under each |
| `azimuth requirement show` prints the fillings together with the sentences they belong to | `azimuth requirement show` prints them together. |
| In the printed statement a term is followed by its filling in parentheses | A caller (a partner, known by its API key) may make up to the limit (100 payout creations) of requests in any window (one minute). |
| In the printed statement a term is never replaced by its filling | A term is followed by its filling and never replaced by it, so the sentence stays the pattern's. |
| Nothing assembled is written to the tree | Nothing assembled is written to the tree. |
| Lint reads each use as its assembled Requirement | Lint, run, status and the views read that one Requirement. |
| `azimuth status` reads each use as its assembled Requirement | With patterns, the four commands read each use as its assembled Requirement, and they show a pattern as an entry of its own. |
| `azimuth check show` reads each use as its assembled Requirement | With patterns, the four commands read each use as its assembled Requirement, and they show a pattern as an entry of its own. |
| `azimuth change diff` reads each use as its assembled Requirement | With patterns, the four commands read each use as its assembled Requirement, and they show a pattern as an entry of its own. |

## Status of a pattern and of its uses

| Behavior | Quote from the design |
| --- | --- |
| A pattern is an entry of its own in `azimuth status` | A pattern is an entry of its own in status and in the change diff, and it has no evidence. |
| A pattern is an entry of its own in `azimuth change diff` | A pattern is an entry of its own in status and in the change diff, and it has no evidence. |
| A pattern that no module uses is shown as used by nothing | A pattern that no module uses is shown as used by nothing, so it never reads as a promise. |
| `azimuth status` names a pattern that no module uses | names a pattern whose approval or Realization Review is owed, with the state of each of its uses, and a pattern that no module uses |
| A pattern with nothing owed is not named by `azimuth status` | A pattern with nothing owed is not named |
| A pattern never shows "proven" | It never shows "proven": evidence is a Check that passed through a door of the system, and a pattern has no door. |
| Totals count the Scenarios of each use | Totals count Scenarios per use, never the pattern's. |
| Totals never count the Scenarios of the pattern itself | Totals count Scenarios per use, never the pattern's. |
| `azimuth status` names each gap that a use has from a Scenario it takes from its pattern | This holds for a Scenario that a use takes from its pattern: adopting a pattern can leave gaps, and status names each one. |
| A module that becomes a use has a gap for each Scenario of the pattern that it never had, until its test exists | A Scenario of the pattern that the module never had is a gap until its test exists. |

## What a pattern change makes owed

| Behavior | Quote from the design |
| --- | --- |
| Until reviews exist, a pattern change makes the Checks of its uses owed | Until then a pattern change makes the Checks of its uses owed, and `azimuth change diff` names the uses it reaches. |
| `azimuth change diff` names the uses that a pattern change reaches | Until then a pattern change makes the Checks of its uses owed, and `azimuth change diff` names the uses it reaches. |
| `azimuth change diff` for a changed pattern names it once, then the uses the change reaches | for a changed pattern, names it once, then the uses the change reaches, and every Check with prose of its own under a changed claim |
| `azimuth change diff` for a changed claim names every Check with prose of its own under it | for a changed pattern, names it once, then the uses the change reaches, and every Check with prose of its own under a changed claim |
| A changed claim of the pattern makes the Check under it owed in every use | the Checks under it in every use, because the claim is part of a Check's fingerprint |
| A changed Scenario of the pattern makes the Checks under it owed in every use | the Checks under it in every use, because the claim is part of a Check's fingerprint |
| A changed claim of the pattern leaves a use's Check with prose of its own not owed | The Check is not owed, because its claim and its code did not change. |
| `azimuth change diff` names a use's Check that has prose of its own under a changed claim | `azimuth change diff` names it |
| A Check of a use that takes the pattern's claim has that claim in its fingerprint | the claim is part of a Check's fingerprint |
| A term added to the pattern is a lint finding in every use, until each use is brought in line | A term added, renamed or removed, or a Scenario removed or renamed |
| A term renamed in the pattern is a lint finding in every use, until each use is brought in line | A term added, renamed or removed, or a Scenario removed or renamed |
| A term removed from the pattern is a lint finding in every use, until each use is brought in line | A term added, renamed or removed, or a Scenario removed or renamed |
| A Scenario removed from the pattern is a lint finding in every use that still has a Check under it | The lint finding for the Check left under it forces that choice in each use. |
| A Scenario renamed in the pattern is a lint finding in every use, until each use is brought in line | A term added, renamed or removed, or a Scenario removed or renamed |
| A Scenario removed from the pattern stays in a use as that use's own when the same change adds it to the use | **A Scenario removed from a pattern is intent removed from every use,** unless the same change adds it to a use as that use's own. |
| A module that becomes a use has each Check that now takes the pattern's claim owed | Its Checks keep their ids, and each Check that now takes the pattern's claim is owed. |
| A module that becomes a use keeps the ids of its Checks | Its Checks keep their ids, and each Check that now takes the pattern's claim is owed. |

## Lint and its exit status for patterns

| Behavior | Quote from the design |
| --- | --- |
| A finding about a pattern fails `azimuth lint` | A finding fails only lint and the commit lane. |
| A finding about a pattern fails `azimuth run --lane commit` | A finding fails only lint and the commit lane. |
| A finding about a pattern does not stop `azimuth run`, `azimuth status` or the other reading commands | work. The affected Check is shown with the state it has |
| A finding about a pattern ends lint with status 1 | a failed Check, an owed Check in the commit lane, a lint finding |
| A Scenario that a use takes from its pattern and gives no Check is no lint finding | A Scenario with no Check is not a lint finding. |

## Questions

- `azimuth status` names "a pattern whose approval or Realization Review is owed". In this rung no approval and no Realization Review exists, since reviews wait for increment 4 and approvals for the server. The design does not say what status shows for a pattern in this rung beyond the pattern that no module uses and the state of each use. The rows fix only the used-by-nothing case and that a pattern with nothing owed is not named. The sentence "A pattern with nothing owed is not named" leaves open whether a used pattern is ever named before reviews exist.
- A pattern's `verification.md` holds claims "with no Check id and no suite". The design does not say what lint or the reader does with a `- Check:` line or a `Suite:` line in a pattern's `verification.md`. It is not said to be a reading error, and it is not in the table of declarations that have no meaning. No row.
- The design does not say what lint says for a use whose pattern folder lacks `verification.md`, `realization.md` or `specification.md`, or for a pattern whose `specification.md` holds no Requirement or two. The sentence "Today a pattern is one Requirement" gives no finding and no reading error for the other counts.
- The design does not say how a filling line `- <term>: <what it is here>` is told apart from an ordinary list item of the use's own prose, which may also begin with a dash and a word. The sentence "Under its heading stand `Pattern: <name>`, one line per term" does not say where the fillings end. No row fixes the boundary.
- The design does not say how a term is marked inside the pattern's statement, so that the assembled text puts the filling after it. The example prints "A caller (a partner, known by its API key) may make up to the limit (100 payout creations) of requests in any window (one minute)." and the pattern's own text is not shown. The row on the printed sentence fixes only the example, and a test must write the pattern's statement in some form that the design does not give.
- The design does not say whether the id of a pattern's Requirement is in the same id space as the Requirement ids of the project. "A Requirement id used twice in the project" is a reading error, and "A pattern's name is its last folder name and is unique in the project" speaks of the name. Whether a use may have the id of a pattern's Requirement, and what the id of a pattern's Requirement heading must be, is not said.
- The design does not say what the fingerprint holds for a Check with prose of its own. The table of the fingerprint says the claim part is "the Check's claim text followed by its effective condition". "The claim is part of a Check's fingerprint" does not say whether the claim of the Check is the pattern's text or its prose when both exist, and the row on a Check with prose that is not owed assumes that the pattern's claim is not its input.
- The table of "When a pattern changes" says a changed Scenario owes "the Checks under it in every use, because the claim is part of a Check's fingerprint". A Scenario's text is not part of a Check's claim, so the design does not say what makes the Check owed when a Scenario changes and its claim does not. The row quotes the cell as it stands, and a test would have to guess the case where only the Scenario changes.
- The design does not say how `--json` shows a pattern in `status-1` and `change-1`, nor which fields hold the assembled Requirement in the output of `azimuth requirement show --json`. "Each has a form for agents with the same content as structured output" is the only sentence, so no row fixes a key name.
- The design does not say what class `azimuth change diff` gives a change to a file in a pattern folder. The table of classes gives `specification.md` class D, `verification.md` class C and `realization.md` class B "by the path", and a pattern's three files bear the same names, but no sentence says that the folder `azimuth/patterns/` is covered. The sentence "Until then a pattern change makes the Checks of its uses owed" says nothing of the class either. No row.
- The design does not say where `Pattern:` has no meaning. The table of declarations that stand where they have no meaning lists `Reuse:`, `Suite:`, `Verification:`, `Realization:` and `Context:` and does not list `Pattern:` or `Term:`. What the reader does with `Pattern:` under a Scenario, under a Check, or twice under one Requirement is not said. No row.
- "Each Scenario of the pattern gets a Check of the use's own" does not say what lint says when a Scenario of the pattern has no Check in a use. The sentence on gaps says status names it and lint does not. The row on gaps follows that sentence, and the question is whether a stale Check under a removed Scenario and a missing Check under an existing one are told apart in the output of status.
- A use may "add Scenarios", and "A Scenario of a use with the id of one of its pattern's Scenarios" is a finding. The design does not say what the message names, nor whether the id of a Scenario is compared inside the use alone or with the pattern's across uses.
- "A term added, renamed or removed, or a Scenario removed or renamed" is a lint finding in every use. A pattern's Scenario that is only added gives no finding, and the design says only that it is a gap in the use. The rows follow this reading, and the design does not say that a Scenario added to a pattern shows in the change diff as reaching the uses.
- The sentence "A pattern that no module uses is shown as used by nothing" does not say whether `azimuth change diff` shows it, or whether lint reports it. The row fixes the status line only.
- The design does not say what `azimuth requirement show` takes as its id for a pattern itself, or whether the command refuses the name of a pattern. The table of the four commands lists the command only "for a use".
- The design does not say whether the near-miss rule applies to a line in a pattern's `specification.md` that nearly spells `Term` when the line stands below the first heading, where a `Term:` line is not read. The row fixes only the rule as written for a first word.
- The design does not say what status prints for the state of each use of a pattern, beyond that it "names" it. A test would have to guess the words.
