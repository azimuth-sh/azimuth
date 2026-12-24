# Patterns: behaviors

A row is one observable fact, and a test shows it. This list has no rows of prose. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built, so each such point is a question at the end and has no row. This list is built after the list of projects of several repositories (`several-repositories.md`), as the design orders it, and after the lists of the earlier rungs, whose reader, lint, status, fingerprint and change diff it extends. A test of this rung shows each row on the sample repository through the CLI: the output of lint and its exit status, `azimuth status`, `azimuth requirement show`, `azimuth check show`, `azimuth change diff` and `azimuth run`, and the `--json` documents of the first four. It never uses another project's names or paths. The examples use the invented payouts product: a pattern `rate-limiting`, and two modules that use it, one for payout creation and one for balance reads.

Several sentences of the design are not rows. What a pattern change makes owed to reviews, and every sentence that says a Realization Review, a Verification Review or an approval of a pattern or of a use goes stale or is owed, wait for increment 4, because nothing records a review before it. A pattern's own approval waits for the server, as every approval does. The sentence that the use's wiring is a root, so that removing the line that applies the shared mechanism makes the use's review stale, is of this kind. So is the sentence that a pattern's status shows its approval and its Realization Review, apart from the one reason that the paragraph on status gives. The rule that a value stands in a Requirement only when somebody outside relies on it is a rule of writing, and no command enforces it. So are the sentences that a use only adds and never removes, replaces or rewords, that a pattern's claim is the one exception to the rule that the claim of each Check says through which door it looks, and that italics mean a term and nothing else. The sentences on the README of a pattern, on "every use takes the whole pattern", on the pattern that split in two, and on the `Open:` line about a pattern of several Requirements say how to write or how to cut a pattern. No command reads them, and the `Open:` line says that nothing has needed it yet. Copying a published pattern, and the rule that content is copied and never pinned, describe what a team does by hand, since no command copies a pattern. The cost lines state risks, and no test shows a risk, apart from the cost line that a pattern edit owes every Check, which repeats what the row on the coarse fingerprint shows. The cost line on `text` in `requirement-1` is a risk too, and the row of that field shows the field. The cost line that a person who opens a use's `specification.md` sees the fillings without their sentences is a risk too, and `azimuth requirement show`, which prints them together, has its rows. The row of the ladder "Before 3: patterns" and the paragraph that orders the rung only order the work, apart from the one sentence of that paragraph about the Checks that a pattern change makes owed. Where the design does not say what a command does, the point is a question at the end and has no row.

Status of this list: read and accepted by a person on 2026-12-05.

## The folder and the name of a pattern

| Behavior | Quote from the design |
| --- | --- |
| A folder under `azimuth/patterns/` is a pattern | A pattern is a folder under `azimuth/patterns/`. |
| A pattern's folder holds `specification.md`, `verification.md` and `realization.md`, like a capability | It holds the three files of a capability and may hold a `README.md`. |
| A pattern's folder may hold a `README.md`, and the folder is still read | It holds the three files of a capability and may hold a `README.md`. |
| A pattern in a folder nested under another folder under `azimuth/patterns/` is found | Folders may nest, and they only organize. |
| A pattern's name is its last folder name | A pattern's name is its last folder name and is unique in the project |
| Moving a pattern's folder to another place under `azimuth/patterns/` renames nothing | so moving a folder renames nothing, as with a Requirement id. |
| Two patterns with one name are a lint finding | Two patterns with one name |
| That finding compares the folders of `azimuth/patterns/` alone | The folders of `azimuth/patterns/` alone |
| A pattern's `specification.md` holds its terms, then one Requirement with its Scenarios | its terms, then one Requirement with its Scenarios |
| A pattern's `verification.md` holds the headings again and, under each Scenario heading, its claim as plain prose | the headings again, and under each Scenario heading its claim as plain prose, with no Check id and no suite |
| A pattern's `realization.md` holds the Requirement heading, its roots and its decisions | the Requirement heading, its roots and its decisions |
| A pattern has no evidence of its own | A pattern has no evidence of its own: each capability that uses it proves it through its own Checks. |
| A folder under `azimuth/patterns/` with no `specification.md` is not a pattern and only organizes | **Only `specification.md` makes a folder a pattern.** A folder without one only organizes. |
| A pattern with no `verification.md` gives each of its Scenarios no claim, so a use's Check there has prose of its own | A pattern with no `verification.md`, or with no claim under one of its Scenarios, gives that Scenario no claim, so each use writes a Check with prose of its own there. |
| A pattern with no claim under one of its Scenarios gives that Scenario no claim, so a use's Check there has prose of its own | A pattern with no `verification.md`, or with no claim under one of its Scenarios, gives that Scenario no claim, so each use writes a Check with prose of its own there. |
| A pattern whose Requirement declares no `Realization:` is read with no `realization.md` | A pattern needs `realization.md` only when its Requirement declares `Realization:`, as a module does. |

## `Term:`, `Fill:` and the declaration words

| Behavior | Quote from the design |
| --- | --- |
| In a pattern, a line `Term: <word>. <definition>` names something a use fills in | A line `Term: <word>. <definition>` names something a use fills in. |
| `Term` is a declaration word in a pattern | In a pattern, `Term` is one as well, and its lines stand at the top of `specification.md`, above the first heading. |
| The `Term:` lines of a pattern stand at the top of its `specification.md`, above the first heading | its lines stand at the top of `specification.md`, above the first heading. |
| A `Term:` line above the first Requirement of a pattern's `specification.md` is read as a term and not as prose | A `Term:` line in a pattern's `specification.md` is the one exception. |
| Other text above the first Requirement of a file stays prose, whatever it looks like | Text above the first Requirement of a file stays prose, whatever it looks like. |
| A `Term:` line stands where it has a meaning above the first heading of a pattern's `specification.md` | above the first heading of a pattern's `specification.md` |
| A `Term:` line under a Requirement of a pattern's `specification.md` is a reading error | A declaration that stands where it has no meaning is a reading error. |
| The message for a `Term:` line under a Requirement names the file and the place where the line belongs | The message names the file and the place where the line belongs. |
| `Pattern` is a declaration word | The declaration words are `Context`, `Realization`, `Verification`, `Reuse`, `Pattern` and `Fill`. |
| `Fill` is a declaration word | The declaration words are `Context`, `Realization`, `Verification`, `Reuse`, `Pattern` and `Fill`. |
| A line in a model file whose first word is one or two letters away from `Pattern` is a lint finding | a line whose first word is one or two letters away from a declaration word is a lint finding |
| A line in a model file whose first word is one or two letters away from `Fill` is a lint finding | a line whose first word is one or two letters away from a declaration word is a lint finding |
| In a capability, a `Term:` line stays prose | In a capability a term stays prose until approvals exist. |
| In a capability, lint reads a `Term:` line as prose and knows no `Term` | Lint reads it as prose and knows no `Term`. |
| In a capability, a `Term:` line draws no near-miss finding | a line that starts with any word other than a declaration word, and a colon, is prose |
| A `Pattern:` line stands where it has a meaning under a Requirement in a capability's `specification.md` | under a Requirement in a module's `specification.md` |
| A `Pattern:` line under a Scenario is a reading error | A declaration that stands where it has no meaning is a reading error. |
| A `Pattern:` line under a Requirement of a pattern's `specification.md` is a reading error | A declaration that stands where it has no meaning is a reading error. |
| A `Pattern:` line in a `verification.md` is a reading error | A declaration that stands where it has no meaning is a reading error. |
| A `Fill:` line stands where it has a meaning under a Requirement in `specification.md` that has `Pattern:` | under a Requirement in `specification.md` that has `Pattern:` |
| A `Fill:` line under a Requirement that has no `Pattern:` line is a reading error | A declaration that stands where it has no meaning is a reading error. |
| The message for a `Fill:` line that stands where it has no meaning names the file and the place where the line belongs | The message names the file and the place where the line belongs. |

## A use

| Behavior | Quote from the design |
| --- | --- |
| A Requirement in a capability with a `Pattern: <name>` line is a use of that pattern | A use is a Requirement in a capability that names a pattern. |
| A use is read as `Pattern: <name>`, a line `Fill: <term>. <what it is here>` for each term, then its own prose, declarations and Scenarios | Under its heading stand `Pattern: <name>`, a line `Fill: <term>. <what it is here>` for each term of the pattern, the use's own prose, its declarations and its own Scenarios. |
| A `Fill:` line is read wherever it stands under the use's heading, among the declarations or after the prose | `Fill:` is a declaration, so it reads the same wherever it stands under the heading. |
| A `Pattern:` that names no pattern is a lint finding | A `Pattern:` that names no pattern |
| That finding compares the use with the folders of `azimuth/patterns/` | The use with the folders of `azimuth/patterns/` |
| A term of the pattern that a use leaves unfilled is a lint finding | A term of the pattern that a use leaves unfilled, or a use's filling for a term the pattern does not have |
| A use's filling for a term the pattern does not have is a lint finding | A term of the pattern that a use leaves unfilled, or a use's filling for a term the pattern does not have |
| Those findings compare the use's fillings with the pattern's `Term:` lines | The use's fillings with the pattern's `Term:` lines |
| A use may add prose of its own | It may add prose and Scenarios. |
| A use may add Scenarios of its own | It may add prose and Scenarios. |
| Each Scenario of the pattern gets a Check of the use's own, with its own id and its own `Suite:` | **Each Scenario of the pattern gets a Check of the use's own,** with its own id and its own `Suite:`. |
| A heading in a use's `verification.md` that its assembled Requirement does not have is a lint finding | A heading in a use's `verification.md` that its assembled Requirement does not have |
| That finding compares the use's `verification.md` with the pattern and the use | The use's `verification.md` with the pattern and the use |
| A marker names the id of the use's Check, so a capability that becomes a use moves no test | Markers name the use's Check ids, so a capability that becomes a use moves no test. |
| A use that shows a Scenario at a second door may have a second Check with prose of its own under that Scenario | A use that shows a Scenario at a second door adds a second Check with prose of its own. |

## Italics and the assembled Requirement

| Behavior | Quote from the design |
| --- | --- |
| A term is marked in italics in the pattern's text, as `*limit*` | **A term is marked in italics wherever the pattern's text uses it, as `*limit*`.** |
| A marked word that is another form of a term, such as `*callers*` for the term `caller`, names no term | The marked words match a term exactly. |
| A word marked in a pattern's `specification.md` that names no term of it is a lint finding | A word marked in a pattern's `specification.md` or `verification.md` that names no term of it |
| A word marked in a pattern's `verification.md` that names no term of it is a lint finding | A word marked in a pattern's `specification.md` or `verification.md` that names no term of it |
| That finding compares the pattern's two files with its `Term:` lines | The pattern's two files with its `Term:` lines |
| A mark in a claim of the pattern gets the use's filling like a mark elsewhere | A mark in a claim gets its filling like any other |
| A term that only the claims of the pattern mark is still a lint finding | but a term that only claims mark is still a lint finding |
| A term that the pattern's statement and Scenarios never mark is a lint finding | A term that the pattern's statement and Scenarios never mark |
| That finding compares the pattern's `Term:` lines with its text | The pattern's `Term:` lines with its text |
| A word left unmarked in a pattern's text is prose and gets no filling, even when it spells a term | A word left unmarked is prose, even when it spells a term. |
| `azimuth requirement show` for a use puts the filling in parentheses after the first marked use of each term in the statement | The assembled Requirement puts the use's filling in parentheses after the first marked use of each term in the statement, in each Scenario and in each claim. |
| `azimuth requirement show` for a use puts the filling in parentheses after the first marked use of each term in each Scenario | The assembled Requirement puts the use's filling in parentheses after the first marked use of each term in the statement, in each Scenario and in each claim. |
| `azimuth check show` for a Check with no prose puts the filling in parentheses after the first marked use of each term in the claim | The assembled Requirement puts the use's filling in parentheses after the first marked use of each term in the statement, in each Scenario and in each claim. |
| A later marked use of a term in the same statement is not followed by the filling | The assembled Requirement puts the use's filling in parentheses after the first marked use of each term in the statement, in each Scenario and in each claim. |
| `azimuth requirement show` for a use prints the pattern's statement and Scenarios, each term followed by the use's filling, then the use's own prose and Scenarios, then the use's Checks | **The core assembles each use into one Requirement:** the pattern's statement and Scenarios, each term followed by the use's filling, then the use's own prose and Scenarios, then the use's Checks. |
| `azimuth requirement show` for a use prints the assembled text with every Scenario and the Checks under each | for a use, prints the assembled text: the pattern's statement with each term followed by its filling, the use's own prose, every Scenario, and the Checks under each |
| `azimuth requirement show` prints the fillings together with the sentences they belong to | `azimuth requirement show` prints them together. |
| In the printed statement a term is followed by its filling in parentheses | A caller (a partner, known by its API key) may make up to the limit (100 payout creations) of requests in any window (one minute). |
| In the printed statement a term is never replaced by its filling | A term is followed by its filling and never replaced by it, so the sentence stays the pattern's. |
| Nothing assembled is written to the tree | Nothing assembled is written to the tree. |
| `azimuth requirement show` given the id of a pattern's Requirement prints the pattern's text with its terms marked | Given the id of a pattern's Requirement, it prints the pattern's text with its terms marked and no fillings, and lists its uses with their state |
| `azimuth requirement show` given the id of a pattern's Requirement prints no fillings | Given the id of a pattern's Requirement, it prints the pattern's text with its terms marked and no fillings, and lists its uses with their state |
| `azimuth requirement show` given the id of a pattern's Requirement lists its uses with their state | Given the id of a pattern's Requirement, it prints the pattern's text with its terms marked and no fillings, and lists its uses with their state |

## The Checks of a use, their claims and their doors

| Behavior | Quote from the design |
| --- | --- |
| A Check of a use with no prose takes the pattern's claim | A Check with no prose takes the pattern's claim. |
| A Check of a use with prose claims its prose | A Check with prose claims its prose. |
| `azimuth check show` for a Check with no prose names the pattern whose claim it takes | for a Check with no prose, names the pattern whose claim it takes |
| `azimuth run` runs the Checks of a use that stand under the Scenarios it takes from its pattern | Lint, run, status and the views read that one Requirement. |
| A Scenario of the pattern's, never given a Check by a use, is a gap and not a lint finding | A Scenario with no Check is not a lint finding. |
| `azimuth check show` for a Check with no prose prints the `about` of its suite above the claim | The door of a use's Check that takes it is the one its suite's `about` says, and `azimuth check show` prints that `about` above the claim. |
| A pattern's claim says what the test shows and names no door | **A pattern's claim names no door.** It says what the test shows. |
| A Check with no prose in a use whose suite has no `about` is a lint finding | A Check with no prose in a use, whose suite has no `about` |
| That finding compares the use's Checks with the suites in the project file | The use's Checks with the suites in the project file |

## The claim part of the fingerprint of a Check of a use

| Behavior | Quote from the design |
| --- | --- |
| The claim part of a Check with no prose is the pattern's claim with each marked term followed by the use's filling | A Check with no prose has the pattern's claim, with each marked term followed by the use's filling, as the claim part of its fingerprint. |
| The claim part of a Check with prose is its prose alone | A Check with prose has its prose alone. |
| A changed filling changes the claim part of each Check of the use whose claim marks that term | So a changed filling owes each Check of the use whose claim marks that term. |
| A changed filling leaves the claim part of a Check of the use whose claim does not mark that term as it was | So a changed filling owes each Check of the use whose claim marks that term. |
| While the fingerprint is coarse, any edit of a pattern makes every Check owed | While the fingerprint is coarse, every file of the repository is an input of every Check, so any edit of a pattern makes every Check owed, as any other edit does. |
| A Check that takes a changed claim is owed with its claim part changed | The parts still tell the reasons apart: a Check that takes a changed claim is owed with its claim part changed, and the others with the files that differ. |
| A Check that does not take a changed claim is owed with the files that differ | The parts still tell the reasons apart: a Check that takes a changed claim is owed with its claim part changed, and the others with the files that differ. |

## Status of a pattern and of its uses

| Behavior | Quote from the design |
| --- | --- |
| A pattern is an entry of its own in `azimuth status` | A pattern is an entry of its own in status and in the change diff, and it has no evidence. |
| A pattern is an entry of its own in `azimuth change diff` | A pattern is an entry of its own in status and in the change diff, and it has no evidence. |
| A pattern that no capability uses is shown as used by nothing | A pattern that no capability uses is shown as used by nothing, so it never reads as a promise. |
| `azimuth status` names a pattern that no capability uses | A pattern that no capability uses is shown as used by nothing. |
| `azimuth status` names a pattern whose Requirement declares `Realization:`, with that review owed | A pattern whose Requirement declares `Realization:` is shown with that review owed, and the reason says "this version records no reviews", as for a module's Requirement. |
| The reason for that pattern says "this version records no reviews" | A pattern whose Requirement declares `Realization:` is shown with that review owed, and the reason says "this version records no reviews", as for a module's Requirement. |
| A pattern whose Requirement declares no `Realization:` and that a capability uses is not named by `azimuth status` | Until approvals and reviews exist, status names a pattern for two reasons only. |
| A pattern with nothing owed is not named by `azimuth status` | A pattern with nothing owed is not named |
| Under a pattern it names, `azimuth status` lists each use by its Requirement id with the state it gives that Requirement | Under a pattern it names, status lists each use by its Requirement id with the state it gives that Requirement, and a use's owed Checks and gaps are named under the use, as for any Requirement. |
| Under a pattern it names, `azimuth status` names the owed Checks and gaps of a use under that use | Under a pattern it names, status lists each use by its Requirement id with the state it gives that Requirement, and a use's owed Checks and gaps are named under the use, as for any Requirement. |
| A pattern never shows "proven" | It never shows "proven": evidence is a Check that passed through a door of the system, and a pattern has no door. |
| Totals count the Scenarios of each use | Totals count Scenarios per use, never the pattern's. |
| Totals never count the Scenarios of the pattern itself | Totals count Scenarios per use, never the pattern's. |
| `azimuth status` names each gap that a use has from a Scenario it takes from its pattern | This holds for a Scenario that a use takes from its pattern: adopting a pattern can leave gaps, and status names each one. |
| A capability that becomes a use has a gap for each Scenario of the pattern that it never had, until its test exists | A Scenario of the pattern that the capability never had is a gap until its test exists. |

## What a pattern change makes owed

| Behavior | Quote from the design |
| --- | --- |
| Until reviews exist, a pattern change makes the Checks of its uses owed | Until then a pattern change makes the Checks of its uses owed, and `azimuth change diff` names the uses it reaches. |
| `azimuth change diff` names the uses that a pattern change reaches | Until then a pattern change makes the Checks of its uses owed, and `azimuth change diff` names the uses it reaches. |
| `azimuth change diff` for a changed pattern names it once, then the uses the change reaches | for a changed pattern, names it once, then the uses the change reaches, and every Check with prose of its own under a changed claim |
| `azimuth change diff` for a changed claim names every Check with prose of its own under it | for a changed pattern, names it once, then the uses the change reaches, and every Check with prose of its own under a changed claim |
| A changed claim of the pattern makes the Check under it that takes it owed in every use | the Checks under it in every use that take it, because a Check's claim is part of its fingerprint |
| A changed claim of the pattern leaves the claim part of a use's Check with prose of its own unchanged | The Check is not owed, because its claim and its code did not change. |
| `azimuth change diff` names a use's Check that has prose of its own under a changed claim | `azimuth change diff` names it |
| A changed Scenario of the pattern leaves the claim part of every Check of every use unchanged | Its Checks are not owed for it, because a Scenario's text is not part of a Check's fingerprint, as in a capability |
| A term added to the pattern is a lint finding in every use, until each use is brought in line | A term added, renamed or removed, or a Scenario removed or renamed |
| A term renamed in the pattern is a lint finding in every use, until each use is brought in line | A term added, renamed or removed, or a Scenario removed or renamed |
| A term removed from the pattern is a lint finding in every use, until each use is brought in line | A term added, renamed or removed, or a Scenario removed or renamed |
| A Scenario renamed in the pattern is a lint finding in every use, until each use is brought in line | A term added, renamed or removed, or a Scenario removed or renamed |
| A Scenario removed from the pattern is a lint finding in every use that still has a Check under it | The lint finding for the Check left under it forces that choice in each use. |
| A Scenario removed from the pattern stays in a use as that use's own when the same change adds it to the use | unless the same change adds it to a use as that use's own. |
| A capability that becomes a use has each Check that now takes the pattern's claim owed | Its Checks keep their ids, and each Check that now takes the pattern's claim is owed. |
| A capability that becomes a use keeps the ids of its Checks | Its Checks keep their ids, and each Check that now takes the pattern's claim is owed. |

## The class of a pattern's files

| Behavior | Quote from the design |
| --- | --- |
| A pattern's files take the class of a capability's file with the same name in `azimuth change diff` | A pattern's files take the class of a capability's file with the same name. |
| A change to a pattern's `specification.md` is class D | Its `specification.md` is class D, its `verification.md` class C, its `realization.md` class B, and its `README.md` class A. |
| A change to a pattern's `verification.md` is class C | Its `specification.md` is class D, its `verification.md` class C, its `realization.md` class B, and its `README.md` class A. |
| A change to a pattern's `realization.md` is class B | Its `specification.md` is class D, its `verification.md` class C, its `realization.md` class B, and its `README.md` class A. |
| A change to a pattern's `README.md` is class A | Its `specification.md` is class D, its `verification.md` class C, its `realization.md` class B, and its `README.md` class A. |
| An edit of a pattern raises the class of a change as the same edit in a capability would | An edit of a pattern raises the class of a change as the same edit in a capability would, although it reaches every use. |

## Reading errors about patterns and their uses

| Behavior | Quote from the design |
| --- | --- |
| A pattern's `specification.md` with no Requirement is a reading error | a `specification.md` in a pattern with no Requirement, or with two. |
| A pattern's `specification.md` with two Requirements is a reading error | a `specification.md` in a pattern with no Requirement, or with two. |
| A `- Check:` line in a pattern's `verification.md` is a reading error | A `- Check:` or `Suite:` line in a pattern's `verification.md`. |
| A `Suite:` line in a pattern's `verification.md` is a reading error | A `- Check:` or `Suite:` line in a pattern's `verification.md`. |
| A Requirement id of a pattern that is also the id of a Requirement in a capability is a reading error | A Requirement id of a pattern that is also the id of another Requirement in the project, in a capability, a mechanism or a pattern. |
| A Requirement id of a pattern that is also the id of another pattern's Requirement is a reading error | A Requirement id of a pattern that is also the id of another Requirement in the project, in a capability, a mechanism or a pattern. |
| Two `Pattern:` lines under one Requirement are a reading error | Two `Pattern:` lines under one Requirement. |
| A Check with no prose under a Scenario whose pattern gives it no claim is a reading error | A Check with no prose under a Scenario whose pattern gives it no claim. |
| A Scenario of a use with the id of one of its pattern's Scenarios is a reading error | A Scenario of a use with the id of one of its pattern's Scenarios |
| A `verification.md` in a folder under `azimuth/patterns/` with no `specification.md` is a reading error | A `verification.md` or `realization.md` in a folder under `azimuth/patterns/` with no `specification.md`. |
| A `realization.md` in a folder under `azimuth/patterns/` with no `specification.md` is a reading error | A `verification.md` or `realization.md` in a folder under `azimuth/patterns/` with no `specification.md`. |
| Two `Fill:` lines for one term under one Requirement are a reading error | Two `Fill:` lines for one term under one Requirement |
| A reading error about a pattern stops every command | A reading error stops every command. |
| A reading error about a pattern ends the command with status 2 | a reading error, a wrong argument, `azimuth run` under a CLI version other than the pinned one, a missing common ancestor, a missing entry for the model repository in `.azimuth/checkouts.toml` |

## Lint and its exit status for patterns

| Behavior | Quote from the design |
| --- | --- |
| A finding about a pattern fails `azimuth lint` | A finding fails only lint and the commit lane. |
| A finding about a pattern fails `azimuth run --lane commit` | A finding fails only lint and the commit lane. |
| A finding about a pattern does not stop `azimuth run`, `azimuth status` or the other reading commands | work. The affected Check is shown with the state it has |
| A finding about a pattern ends lint with status 1 | a failed Check, an owed Check in the commit lane, a lint finding |
| A Scenario that a use takes from its pattern and gives no Check is no lint finding | A Scenario with no Check is not a lint finding. |

## The fields that patterns add to the `--json` documents

| Behavior | Quote from the design |
| --- | --- |
| The documents `status-2`, `requirement-2`, `check-1` and `change-1` keep their format names with patterns | **Patterns add fields to four documents, and no format number goes up.** |
| `azimuth status --json` has `patterns`, one entry for every pattern of the project | `patterns`, every pattern of the project |
| Each entry of `patterns` in `azimuth status --json` has `name`, `folder`, `requirement`, `realization` and `uses` | each with `name`, `folder`, `requirement`, `realization` and `uses` |
| `uses` of a pattern in `azimuth status --json` holds the Requirement ids of its uses | `uses`, the Requirement ids of its uses |
| `uses` of a pattern that no capability uses is an empty list | a list of Requirement ids, empty for a pattern that no capability uses |
| A Requirement entry of a use in `azimuth status --json` has `pattern`, the name of its pattern | A Requirement entry of a use has `pattern`, the name of its pattern |
| `azimuth requirement show --json` for a use has `pattern` | for a use, `pattern`, `fills` |
| `azimuth requirement show --json` for a use has `fills`, each with `term` and `value` | `fills`, each with `term` and `value` |
| `azimuth requirement show --json` for a use has `text`, the assembled Requirement as the text output prints it | `text`, the assembled Requirement as the text output prints it |
| `azimuth requirement show --json` given the id of a pattern's Requirement has the fields of its entry in `patterns` | Given the id of a pattern's Requirement, the fields of its entry in `patterns` |
| `azimuth requirement show --json` given the id of a pattern's Requirement has `text` with its terms marked and no fillings | and `text` with its terms marked and no fillings |
| `azimuth check show --json` has `pattern`, the name of the pattern whose claim the Check takes | `pattern`, the name of the pattern whose claim the Check takes |
| `azimuth check show --json` has no `pattern` for a Check with prose | absent for a Check with prose |
| `claim` in `azimuth check show --json` holds the claim with the use's fillings | `claim` holds the claim with the use's fillings |
| `azimuth change diff --json` has `patterns` with `added`, `changed` and `removed` as lists of pattern names | `patterns`, with `added`, `changed` and `removed` as lists of pattern names |
| `azimuth change diff --json` has `uses_reached`, the Requirement ids of the uses that a changed pattern reaches | `uses_reached`, the Requirement ids of the uses that a changed pattern reaches |
| `azimuth change diff --json` has `checks_with_own_claim`, the Checks with prose of their own under a changed claim | `checks_with_own_claim`, the Checks with prose of their own under a changed claim |

## Questions

- The table of reading errors names the new cases of "A pattern and its uses" and the sentence "The message names the file and the place where the line belongs" speaks of a declaration. The design does not say what the message names for the other cases, such as a Requirement id shared by a pattern and a module, or a Scenario of a use with the id of one of its pattern's Scenarios. The rows fix only that each is a reading error.
- "A Scenario with no Check is not a lint finding" and "A Scenario of the pattern that the module never had is a gap until its test exists" speak of a Scenario that a use never gave a Check. The design does not say whether a Scenario that is only added to a pattern shows in `azimuth change diff` as reaching the uses. "for a changed pattern, names it once, then the uses the change reaches" does not say which changes reach a use when no Check changes.
- "A pattern that no module uses is shown as used by nothing" does not say whether `azimuth change diff` shows it, or whether lint reports it. The row fixes the status line only.
- "Until approvals and reviews exist, status names a pattern for two reasons only." A pattern that declares `Realization:` and that no module uses meets both reasons. The design does not say whether status names it once with both reasons or twice. No row.
