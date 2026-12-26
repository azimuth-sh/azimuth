# alpha.14, names and declarations: behaviors

A row is one observable fact, and a test shows it. This list has no rows of prose. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built and has no row. This list covers steps 1 to 7 of the alpha.14 build order, one section for each step. Each section has three tables: the behaviors the step adds or changes, the older rows that the changed ones replace, and the older rows that the step removes. A table with no rows is left out. A row that is replaced or removed stands in its older list no longer.

Status of this list: read and accepted by a person on 2026-12-24.

## Step 1. Capability folders

| Behavior | Quote from the design |
| --- | --- |
| The model is read from capability folders at any depth under `azimuth/capabilities/` | **A capability is a folder under `azimuth/capabilities/`, at any depth.** |
| A capability folder may lack any of its files, and that is not a finding | All of them are optional. |
| Two Requirements with one id in different capabilities are a reading error | **A Requirement id is unique in the whole project and does not contain the capability path.** |
| Moving a capability folder changes no Requirement id and no fingerprint of a claim | Moving a capability is a rename of a folder, and no Requirement gets a new identity. |
| `azimuth init` creates no Requirement and no capability | After `azimuth init` nothing is visible. |
| The `status-2` document lists every Requirement, also the proven ones, and the text lists only the incomplete ones | every Requirement, also the proven ones. The text output lists only the incomplete ones |
| `capability` is the folder path under `azimuth/capabilities` | the folder path under `azimuth/capabilities` |
| The document of `azimuth requirement show` is `requirement-2`: `format`, and beside it the fields that one Requirement entry has in `status-2` | `format`, and beside it the fields of one Requirement entry of `status-2` |
| In a capability, a `Term:` line stays prose | In a capability a term stays prose until approvals exist. |
| In a capability, lint reads a `Term:` line as prose and knows no `Term` | Lint reads it as prose and knows no `Term`. |
| In a capability, a `Term:` line draws no near-miss finding | a line that starts with any word other than a declaration word, and a colon, is prose |
| A Requirement in a capability with a `Pattern: <name>` line is a use of that pattern | A use is a Requirement in a capability that names a pattern. |
| A Requirement that becomes a use keeps the markers of its tests, because a marker names the id of the use's Check | Markers name the use's Check ids, so a Requirement that becomes a use keeps the markers of its tests. |
| A pattern that no capability uses is shown as used by nothing | A pattern that no capability uses is shown as used by nothing, so it never reads as a promise. |
| `azimuth status` names a pattern that no capability uses | A pattern that no capability uses is shown as used by nothing. |
| A capability that becomes a use has a gap for each Scenario of the pattern that it never had, until its test exists | A Scenario of the pattern that the capability never had is a gap until its test exists. |
| A capability that becomes a use has each Check that now takes the pattern's claim owed | Its Checks keep their ids, and each Check that now takes the pattern's claim is owed. |
| A capability that becomes a use keeps the ids of its Checks | Its Checks keep their ids, and each Check that now takes the pattern's claim is owed. |
| A pattern's files take the class of a capability's file with the same name in `azimuth change diff` | A pattern's files take the class of a capability's file with the same name. |
| An edit of a pattern raises the class of a change as the same edit in a capability would | An edit of a pattern raises the class of a change as the same edit in a capability would, although it reaches every use. |
| A Requirement id of a pattern that is also the id of a Requirement in a capability is a reading error | A Requirement id of a pattern that is also the id of another Requirement in the project, in a capability, a mechanism or a pattern. |
| `uses` of a pattern that no capability uses is an empty list | a list of Requirement ids, empty for a pattern that no capability uses |

| Replaces | In |
| --- | --- |
| The model is read from module folders at any depth under `azimuth/model/` | `1.md` |
| A module folder may lack any of its files, and that is not a finding | `1.md` |
| Two Requirements with one id in different modules are a reading error | `1.md` |
| Moving a module folder changes no Requirement id and no fingerprint of a claim | `1.md` |
| It creates no Requirement and no module | `1.md` |
| The `status-1` document lists every Requirement, also the proven ones, and the text lists only the incomplete ones | `1.md` |
| `module` is the folder path under `azimuth/model` | `1.md` |
| The document of `azimuth requirement show` is `requirement-1`: `format`, and beside it the fields that one Requirement entry has in `status-1` | `1.md` |
| In a module, a `Term:` line stays prose | `patterns.md` |
| In a module, lint reads a `Term:` line as prose and knows no `Term` | `patterns.md` |
| In a module, a `Term:` line draws no near-miss finding | `patterns.md` |
| A Requirement in a module with a `Pattern: <name>` line is a use of that pattern | `patterns.md` |
| A marker names the id of the use's Check, so a module that becomes a use moves no test | `patterns.md` |
| A pattern that no module uses is shown as used by nothing | `patterns.md` |
| `azimuth status` names a pattern that no module uses | `patterns.md` |
| A module that becomes a use has a gap for each Scenario of the pattern that it never had, until its test exists | `patterns.md` |
| A module that becomes a use has each Check that now takes the pattern's claim owed | `patterns.md` |
| A module that becomes a use keeps the ids of its Checks | `patterns.md` |
| A pattern's files take the class of a module's file with the same name in `azimuth change diff` | `patterns.md` |
| An edit of a pattern raises the class of a change as the same edit in a module would | `patterns.md` |
| A Requirement id of a pattern that is also the id of a Requirement in a module is a reading error | `patterns.md` |
| `uses` of a pattern that no module uses is an empty list | `patterns.md` |

## Step 2. The intent file is `intent.md`

| Behavior | Quote from the design |
| --- | --- |
| A capability's Requirements and Scenarios are read from its `intent.md` | Its terms and its own Requirements |
| A `Reuse:` line in `intent.md`, or in `verification.md` under no Check, is a reading error | **A declaration that stands where it has no meaning is a reading error.** |
| It reports a heading in `verification.md` whose id exists nowhere in `intent.md` | An id is written in up to three files and in the markers, so a rename touches all of them, and lint names every place that disagrees. |
| Text above the first Requirement in `intent.md` is prose, also under a heading that says `Term`, and gives no finding | Until approvals exist, a definition is plain prose above the first Requirement in `intent.md`. Lint reads it as prose and knows no `Term`. |
| A change to `intent.md`, a rigor declaration, the project file or an installed skill file makes the class D | **A change to a rigor declaration is class D.** |
| The reader accepts `Context:` under a Requirement in `intent.md` | under a Requirement or Scenario in `intent.md` |
| The reader accepts `Context:` under a Scenario in `intent.md` | under a Requirement or Scenario in `intent.md` |
| Several keys are read from several lines under the same heading | Several keys use several lines under the same heading in `intent.md`. |
| Changing a condition makes the Check owed with "claim changed" | A changed condition makes the Check owed with "claim changed", also when a provider has removed the intent file from its files. |
| A `Suite:` under a Requirement in `intent.md` is a reading error | **A declaration that stands where it has no meaning is a reading error.** |
| A `Suite:` under a Scenario in `intent.md` is a reading error | **A declaration that stands where it has no meaning is a reading error.** |
| A pattern's folder holds `intent.md`, `verification.md` and `realization.md`, like a capability | It holds the three files of a capability and may hold a `README.md`. |
| A pattern's `intent.md` holds its terms, then one Requirement with its Scenarios | its terms, then one Requirement with its Scenarios |
| A folder under `azimuth/patterns/` with no `intent.md` is not a pattern and only organizes | **Only `intent.md` makes a folder a pattern.** A folder without one only organizes. |
| `Term` is a declaration word in a pattern | In a pattern, `Term` is one as well, and its lines stand at the top of `intent.md`, above the first heading. |
| The `Term:` lines of a pattern stand at the top of its `intent.md`, above the first heading | its lines stand at the top of `intent.md`, above the first heading. |
| A `Term:` line above the first Requirement of a pattern's `intent.md` is read as a term and not as prose | There are two exceptions: a `Term:` line in a pattern's `intent.md` |
| A `Term:` line stands where it has a meaning above the first heading of a pattern's `intent.md` | above the first heading of a pattern's `intent.md` |
| A `Term:` line under a Requirement of a pattern's `intent.md` is a reading error | A declaration that stands where it has no meaning is a reading error. |
| A `Pattern:` line stands where it has a meaning under a Requirement in a capability's `intent.md` | under a Requirement in a capability's `intent.md` |
| A `Pattern:` line under a Requirement of a pattern's `intent.md` is a reading error | A declaration that stands where it has no meaning is a reading error. |
| A `Fill:` line stands where it has a meaning under a Requirement in `intent.md` that has `Pattern:` | under a Requirement in `intent.md` that has `Pattern:` |
| A word marked in a pattern's `intent.md` that names no term of it is a lint finding | A word marked in a pattern's `intent.md` or `verification.md` that names no term of it |
| A word marked in a pattern's `verification.md` that names no term of it is a lint finding | A word marked in a pattern's `intent.md` or `verification.md` that names no term of it |
| A change to a pattern's `intent.md` is class D | Its `intent.md` is class D, its `verification.md` class C, its `realization.md` class B, and its `README.md` class A. |
| A change to a pattern's `verification.md` is class C | Its `intent.md` is class D, its `verification.md` class C, its `realization.md` class B, and its `README.md` class A. |
| A change to a pattern's `realization.md` is class B | Its `intent.md` is class D, its `verification.md` class C, its `realization.md` class B, and its `README.md` class A. |
| A change to a pattern's `README.md` is class A | Its `intent.md` is class D, its `verification.md` class C, its `realization.md` class B, and its `README.md` class A. |
| A pattern's `intent.md` with no Requirement is a reading error | an `intent.md` in a pattern with no Requirement, or with two. |
| A pattern's `intent.md` with two Requirements is a reading error | an `intent.md` in a pattern with no Requirement, or with two. |
| A `verification.md` in a folder under `azimuth/patterns/` with no `intent.md` is a reading error | A `verification.md` or `realization.md` in a folder under `azimuth/patterns/` with no `intent.md`. |
| A `realization.md` in a folder under `azimuth/patterns/` with no `intent.md` is a reading error | A `verification.md` or `realization.md` in a folder under `azimuth/patterns/` with no `intent.md`. |

| Replaces | In |
| --- | --- |
| A `Reuse:` line in `specification.md`, or in `verification.md` under no Check, is a reading error | `1.md` |
| It reports a heading in `verification.md` whose id exists nowhere in `specification.md` | `1.md` |
| Text above the first Requirement in `specification.md` is prose, also under a heading that says `Term`, and gives no finding | `1.md` |
| A change to `specification.md`, a rigor declaration, the project file or an installed skill file makes the class D | `1.md` |
| The reader accepts `Context:` under a Requirement in `specification.md` | `contexts-conditions.md` |
| The reader accepts `Context:` under a Scenario in `specification.md` | `contexts-conditions.md` |
| Several keys are read from several lines under the same heading | `contexts-conditions.md` |
| Changing a condition makes the Check owed with "claim changed" | `contexts-conditions.md` |
| A `Suite:` under a Requirement in `specification.md` is a reading error | `check-names-its-suite.md` |
| A `Suite:` under a Scenario in `specification.md` is a reading error | `check-names-its-suite.md` |
| A pattern's folder holds `specification.md`, `verification.md` and `realization.md`, like a module | `patterns.md` |
| A pattern's `specification.md` holds its terms, then one Requirement with its Scenarios | `patterns.md` |
| A folder under `azimuth/patterns/` with no `specification.md` is not a pattern and only organizes | `patterns.md` |
| `Term` is a declaration word in a pattern | `patterns.md` |
| The `Term:` lines of a pattern stand at the top of its `specification.md`, above the first heading | `patterns.md` |
| A `Term:` line above the first Requirement of a pattern's `specification.md` is read as a term and not as prose | `patterns.md` |
| A `Term:` line stands where it has a meaning above the first heading of a pattern's `specification.md` | `patterns.md` |
| A `Term:` line under a Requirement of a pattern's `specification.md` is a reading error | `patterns.md` |
| A `Pattern:` line stands where it has a meaning under a Requirement in a module's `specification.md` | `patterns.md` |
| A `Pattern:` line under a Requirement of a pattern's `specification.md` is a reading error | `patterns.md` |
| A `Fill:` line stands where it has a meaning under a Requirement in `specification.md` that has `Pattern:` | `patterns.md` |
| A word marked in a pattern's `specification.md` that names no term of it is a lint finding | `patterns.md` |
| A word marked in a pattern's `verification.md` that names no term of it is a lint finding | `patterns.md` |
| A change to a pattern's `specification.md` is class D | `patterns.md` |
| A change to a pattern's `verification.md` is class C | `patterns.md` |
| A change to a pattern's `realization.md` is class B | `patterns.md` |
| A change to a pattern's `README.md` is class A | `patterns.md` |
| A pattern's `specification.md` with no Requirement is a reading error | `patterns.md` |
| A pattern's `specification.md` with two Requirements is a reading error | `patterns.md` |
| A `verification.md` in a folder under `azimuth/patterns/` with no `specification.md` is a reading error | `patterns.md` |
| A `realization.md` in a folder under `azimuth/patterns/` with no `specification.md` is a reading error | `patterns.md` |

## Step 3. Evidence declarations in `verification.md`

| Behavior | Quote from the design |
| --- | --- |
| A line that starts with `Context`, `Checks`, `Review`, `Focus` or `Reuse` and a colon is read as a declaration, wherever it stands under its heading | A line that starts with a declaration word and a colon is a declaration, wherever it stands under its heading |
| A review is declared as `Review: required`, in `verification.md` | A review is declared as `Review: required`, in `verification.md`. |
| A line whose first word is one or two letters away from `Checks`, `Review` or `Focus` is a lint finding | a line whose first word is one or two letters away from a declaration word is a lint finding |
| A line above the first Requirement heading of `verification.md` whose first word is one or two letters away from `Checks`, `Review` or `Focus` is a lint finding | a misspelled declaration there would leave every Requirement below it without the evidence it was meant to require |
| `Checks:` and `Review:` lines above the first Requirement heading of a `verification.md` are read as declarations and not as prose | the lines `Checks:`, `Review:` and `Focus:` in `verification.md`. |
| A declaration at the top of a capability's `verification.md` applies to every Requirement of that capability | One at the top applies to every Requirement of the capability and of the capabilities nested in it |
| A declaration at the top of a capability's `verification.md` applies to every Requirement of the capabilities nested in it | One at the top applies to every Requirement of the capability and of the capabilities nested in it |
| A nested capability cannot turn off a declaration of a capability above it | and a nested capability cannot turn it off. |
| A declaration under one Requirement applies to that Requirement | A declaration stands at the top of a capability, above the first Requirement heading, or under one Requirement. |
| A `verification.md` that holds a declaration and no Check is read | A capability with only a review keeps a `verification.md` with the declaration and no Checks. |
| `Focus:` under `Review: required` is read and may be left out | **`Focus:` is optional and stands under `Review: required`.** |
| `Review: required, <n> reviewers` with n of 2 or more is read as a review that asks for n reviewers | **`Review: required, <n> reviewers` asks for n reviewers.** |
| `Checks:` with a value other than `required` is a reading error | `Checks:` with a value other than `required`. |
| `Review:` with a value other than `required` or `required, <n> reviewers` is a reading error | `Review:` with a value other than `required` or `required, <n> reviewers` with n of 2 or more |
| `Review: required, 1 reviewer` is a reading error | `Review: required, 1 reviewer` is one too. |
| A `Checks:` or `Review:` line in `intent.md` is a reading error | **A declaration that stands where it has no meaning is a reading error.** |
| A `Checks:` or `Review:` line under a Scenario heading in `verification.md` is a reading error | **A declaration that stands where it has no meaning is a reading error.** |
| A `Focus:` line under a Requirement whose review is not required at any level is a reading error | under a Requirement in `verification.md` whose review is required by a `Review:` at any level |
| Lint does not report a Scenario that has no Check, unless `Checks: required` applies to its Requirement | A Scenario with no Check is not a lint finding, unless `Checks: required` applies to its Requirement. |
| Lint reports each Scenario that has no Check where `Checks: required` applies to its Requirement | a Check for each Scenario. A Scenario with no Check is a lint finding |
| A Scenario of the pattern's, never given a Check by a use, is a gap and not a lint finding when `Checks: required` does not apply | A Scenario with no Check is not a lint finding, unless `Checks: required` applies to its Requirement. |
| A Scenario that a use takes from its pattern and gives no Check is no lint finding when `Checks: required` does not apply | A Scenario with no Check is not a lint finding, unless `Checks: required` applies to its Requirement. |
| A pattern's `verification.md` holds the headings again, the declarations of the pattern's Requirement and, under each Scenario heading, its claim as plain prose | the headings again, the declarations of the pattern's Requirement, and under each Scenario heading its claim as plain prose, with no Check id and no suite |
| A pattern whose Requirement's review is not required is read with no `realization.md` | A pattern needs `realization.md` only when its Requirement's review is required, as a capability does. |
| `Pattern` is a declaration word | The declaration words are `Context`, `Checks`, `Review`, `Focus`, `Reuse`, `Pattern` and `Fill`. |
| `Fill` is a declaration word | The declaration words are `Context`, `Checks`, `Review`, `Focus`, `Reuse`, `Pattern` and `Fill`. |
| `azimuth status` names a pattern whose Requirement's review is required, with that review owed | A pattern whose Requirement's review is required is shown with that review owed, and the reason says "this version records no reviews", as for a capability's Requirement. |
| The reason for that pattern says "this version records no reviews" | A pattern whose Requirement's review is required is shown with that review owed, and the reason says "this version records no reviews", as for a capability's Requirement. |
| A pattern whose Requirement's review is not required and that a capability uses is not named by `azimuth status` | Until approvals and reviews exist, status names a pattern for two reasons only. |
| `Suite:` is one of the declaration words that read the same wherever they stand under the Check, before or after the claim or `Reuse:` | `Context:`, `Checks:`, `Review:`, `Focus:`, `Reuse:` and `Suite:` all read the same way. |
| The document of `azimuth change diff` is `change-2` with these fields | `target`, `base`, `class`, then `requirements`, `scenarios` and `checks`, each with `added`, `changed` and `removed`. Then `markers_removed`, `not_compared`, `rigor_lowered` and `suites_moved` |
| In `change-2`, `class` is one letter, a Scenario is written `requirement/scenario`, `markers_removed` is a number and `rigor_lowered` is a list | `class` is one letter. Lists hold ids, a Scenario as `requirement/scenario`. `markers_removed` is a number. `rigor_lowered` is a list whose entries hold `kind` and either `check` or `requirement`. `suites_moved` is a list whose entries hold `check`, `from` and `to`. With nothing to show, the text is one line and the document says class `A` with empty lists |
| A Check that moves to another suite is not an entry of `rigor_lowered` in `change-2` | A Check that moves to another suite is not "rigor lowered", because the core cannot rank suites. |
| `change-2` lists a Check whose `Suite:` line changed as changed | its claim, its Requirement, its Scenario, its `Suite:` line or its `Reuse:` line changed |
| `change-2` holds `suites_moved` | Then `markers_removed`, `not_compared`, `rigor_lowered` and `suites_moved` |
| The documents `status-2`, `requirement-2`, `check-1` and `change-2` keep their format names with patterns | **Patterns add fields to four documents, and no format number goes up.** |
| An entry of `rigor_lowered` holds the kind `reuse`, `checks`, `review`, `reviewers` or `focus`, and the Check or the Requirement that lost the declaration | An entry holds its `kind`, which is `reuse`, `checks`, `review`, `reviewers` or `focus`, and the `check` or the `requirement` that lost it. |
| A change that removes `Checks: required` is class D | **Removing or loosening a declaration makes the change class D.** |
| A change that removes `Review: required` is class D | **Removing or loosening a declaration makes the change class D.** |
| A change that removes `Checks: required` prints "rigor lowered" and lists an entry of the kind `checks` | A removed `Reuse:` line counts, and so does a removed `Checks: required` or `Review: required`. |
| A change that lowers the count of reviewers is class D | Lowering the count of reviewers loosens the declaration. |
| A change that lowers the count of reviewers prints "rigor lowered" | A lower count of reviewers loosens a declaration and counts too. |
| The entry for a lower count of reviewers, with the review still required, has the kind `reviewers` | The kind `reviewers` means that the count of reviewers went down while the review stays required. |
| A change that removes a `Focus:` line is class D | **Removing or loosening a declaration makes the change class D.** |
| A change that removes a `Focus:` line lists a `rigor_lowered` entry of the kind `focus` | The kind `focus` means that a `Focus:` line was removed, and the entry holds the Requirement's id. |
| A Requirement whose review declaration changed is on the changed list of `change-2` | its text above its first Scenario, its capability, or its evidence declarations changed |
| A changed `Checks:`, `Review:` or `Focus:` at any level puts the Requirement on the changed list of `change-2` | what `Checks:`, `Review:` and `Focus:` require of it, from every level. |
| A declaration removed from the top of a capability gives one `rigor_lowered` entry for each Requirement whose required evidence goes down | A declaration removed from the top of a capability gives one entry for each Requirement whose required evidence goes down. |
| Moving a top line under each Requirement adds no entry to `rigor_lowered` | A change that moves that line under each of the three Requirements lowers nothing and adds no entry. |
| A `Focus:` line may rest on a `Review: required` at any level | The `Review: required` may stand under the Requirement, at the top of its capability or of a capability above, or come from its pattern. |
| Two `Focus:` lines are two questions | Two `Focus:` lines add two questions, and the review answers each. |
| A `Focus:` line above the first Requirement heading is a reading error | A `Focus:` above the first Requirement heading is a reading error, because a question belongs to one Requirement. |

| Replaces | In |
| --- | --- |
| A line that starts with `Context`, `Realization`, `Verification` or `Reuse` and a colon is read as a declaration, wherever it stands under its heading | `1.md` |
| A review is declared as `Verification: reviewed` or `Realization: reviewed` | `1.md` |
| It does not report a Scenario that has no Check | `1.md` |
| A Scenario of the pattern's, never given a Check by a use, is a gap and not a lint finding | `patterns.md` |
| A Scenario that a use takes from its pattern and gives no Check is no lint finding | `patterns.md` |
| A pattern's `verification.md` holds the headings again and, under each Scenario heading, its claim as plain prose | `patterns.md` |
| A pattern whose Requirement declares no `Realization:` is read with no `realization.md` | `patterns.md` |
| `Pattern` is a declaration word | `patterns.md` |
| `Fill` is a declaration word | `patterns.md` |
| `azimuth status` names a pattern whose Requirement declares `Realization:`, with that review owed | `patterns.md` |
| The reason for that pattern says "this version records no reviews" | `patterns.md` |
| A pattern whose Requirement declares no `Realization:` and that a module uses is not named by `azimuth status` | `patterns.md` |
| `Suite:` is one of the declaration words that read the same wherever they stand under the Check, before or after the claim or `Reuse:` | `check-names-its-suite.md` |
| Its document is `change-1` with these fields | `1.md` |
| In `change-1`, `class` is one letter, a Scenario is written `requirement/scenario`, `markers_removed` is a number and `rigor_lowered` is a list | `1.md` |
| A Check that moves to another suite is not an entry of `rigor_lowered` in `change-1` | `check-names-its-suite.md` |
| `change-1` lists a Check whose `Suite:` line changed as changed | `check-names-its-suite.md` |
| `change-1` holds `suites_moved` | `check-names-its-suite.md` |
| The documents `status-1`, `requirement-1`, `check-1` and `change-1` keep their format names with patterns | `patterns.md` |
| An entry of `rigor_lowered` holds the kind `reuse`, `verification` or `realization`, and the Check or the Requirement that lost the declaration | `1.md` |

| Removed | From | Why |
| --- | --- | --- |
| A `Verification:` or `Realization:` line in `verification.md` is a reading error | `1.md` | The design has no `Verification:` or `Realization:` declaration any more; alpha.14 reads no such line and gives it no error, because the one project on the old forms moves in one sweep. |

## Step 4. A use takes its pattern's declarations

| Behavior | Quote from the design |
| --- | --- |
| A use of a pattern takes the pattern's `Review:` declaration, so status shows the use's review as owed | **A use takes its pattern's `Checks:` and `Review:` declarations.** |
| A use of a pattern takes the pattern's `Checks:` declaration, so a Scenario of the use with no Check is a lint finding | **A use takes its pattern's `Checks:` and `Review:` declarations.** |
| A use that asks for more reviewers than its pattern does is not a lint finding | A use may raise them, such as asking for more reviewers, and may not lower them. |
| A use that declares `Review: required` under a pattern that asks for 2 reviewers is a lint finding | A lower declaration in a use is a lint finding, because the pattern promises its rigor for every use. |
| That finding compares the use's `verification.md` with the pattern's | The use's `verification.md` with the pattern's |
| A use that declares fewer reviewers than its pattern still asks for the pattern's count | The review of such a use still asks for the pattern's count, here two reviewers. |

## Step 5. One review in the documents, and "not assessed"

| Behavior | Quote from the design |
| --- | --- |
| For a Requirement whose review is not required, `azimuth status` says "not reviewed" | **A Requirement may have Checks and no `Review: required`.** The Checks run and pass, nobody reviews whether they are adequate, and status reads "not reviewed". |
| The `reason` of an owed review is exactly `this version records no reviews` | the reason says "this version records no reviews" |
| The document of `azimuth status` is `status-2` with these fields | `requirements`, each with `id`, `capability` or `mechanism`, `state`, `review`, `approval` and `scenarios`. Each Scenario has `id` and `checks`. Each Check has `id`, `state`, `reason` and `detail`. Then `skipped_records` and `process` |
| In `status-2`, `review` holds a `state` of `not reviewed` or `owed`, with a `reason` when owed | `state` is `not reviewed`, `current` or `owed`, with `reason` when owed. |
| `azimuth requirement show <id>` prints the Scenarios, the Checks under each with their state, the review and the approval | how does this Requirement stand? Its Scenarios, the Checks under each with their state, its review, its approval |
| A `requirement-2` document holds one `review` | `status-2` and `requirement-2` hold one `review`. |
| Each entry of `patterns` in `azimuth status --json` has `name`, `folder`, `requirement`, `review` and `uses` | each with `name`, `folder`, `requirement`, `review` and `uses` |
| `status-2` prints no `independence`, because no review has a record in this version | `independence` stands only in a review that has a record, and it is `not checked` until work records exist. |
| The `state` of a Requirement in `status-2` is `proven`, `incomplete` or `not assessed` | `proven`, `incomplete` or `not assessed`, see Not assessed |
| A Requirement with no Check required, no review required and no Check under any Scenario is not assessed | **A Requirement is not assessed when no Check and no review is required of it and none of its Scenarios has a Check.** |
| `azimuth status` shows a Requirement that is not assessed as neither proven nor incomplete | Status shows it as neutral: it is neither proven nor incomplete |
| The quiet line of `azimuth status` counts the Requirements that are not assessed apart | its quiet line counts the ones not assessed apart |
| `azimuth status` names a Scenario with no Check when its Requirement has at least one Check, or a `Checks:` or `Review:` declaration | A Scenario with no Check is a gap when its Requirement has at least one Check, or a `Checks:` or `Review:` declaration, and status names it. |

| Replaces | In |
| --- | --- |
| For a Requirement that declares no Verification Review it says "verification: not reviewed" | `1.md` |
| For a Requirement that declares no Realization Review it says "realization: not reviewed" | `1.md` |
| The `reason` of an owed review is exactly `this version records no reviews` | `1.md` |
| Its document is `status-1` with these fields | `1.md` |
| `verification` and `realization` hold a `state` of `not reviewed` or `owed`, with a `reason` when owed | `1.md` |
| `azimuth requirement show <id>` prints the Scenarios, the Checks under each with their state, the reviews and the approval | `1.md` |
| Each entry of `patterns` in `azimuth status --json` has `name`, `folder`, `requirement`, `realization` and `uses` | `patterns.md` |
| It names a Scenario that has no Check | `1.md` |

## Step 6. External components, an optional `report`, and sides

| Behavior | Quote from the design |
| --- | --- |
| A component's `report`, when it has one, is the absolute path where its report is exposed | `report`, optional, the absolute path under its existing door where its report is exposed |
| A component with no `report` is read and is no reading error | `report`, optional, the absolute path under its existing door where its report is exposed |
| A component with no `name` is a reading error | a missing component `name` or `areas`; an undeclared area; a report path that does not start with `/`; a field of the wrong TOML type, including `starts` other than a list of names |
| A component with no `areas` is a reading error | a missing component `name` or `areas`; an undeclared area; a report path that does not start with `/`; a field of the wrong TOML type, including `starts` other than a list of names |
| A component whose `areas` names an undeclared area is a reading error | a missing component `name` or `areas`; an undeclared area; a report path that does not start with `/`; a field of the wrong TOML type, including `starts` other than a list of names |
| A `report` path that does not start with `/` is a reading error | a missing component `name` or `areas`; an undeclared area; a report path that does not start with `/`; a field of the wrong TOML type, including `starts` other than a list of names |
| A component field of the wrong TOML type is a reading error | a missing component `name` or `areas`; an undeclared area; a report path that does not start with `/`; a field of the wrong TOML type, including `starts` other than a list of names |
| A `starts` that is not a list of names is a reading error | a missing component `name` or `areas`; an undeclared area; a report path that does not start with `/`; a field of the wrong TOML type, including `starts` other than a list of names |
| An area of an external component may mount nothing | Such an area may mount nothing, or mount the files the project keeps for the component. |
| A component may declare `sides`, the names of its component sides | **A component may declare sides with the optional key `sides` on its `[[component]]` entry.** |
| A component with no structure profile may have any side names | A component with no structure profile may have any names. |
| Lint reports a `Context:` key that is listed only for components that declare no `report` | A key listed only for components that declare no `report`, whether or not a `Context:` line names it |
| Lint reports such a key also when no `Context:` line names it | A key listed only for components with no `report` is a lint finding, whether or not a `Context:` line names it, because no launch can apply it. |
| A condition on a key that only a component with no `report` would apply never matches | a condition on a key that only such a component would apply never matches |
| The run request carries `components`, one entry with `name` and `report` path for each component in the suite's `starts` that declares a `report` | and `components`, one entry with `name` and `report` path for each component in `starts` that declares a `report`. |
| A component in `starts` with no `report` gets no entry in the request and gives no reads | A component in `starts` with no `report` gets no entry and gives no reads. |
| Any area may have `mounts = []`, and no key marks a component as external | **Any area may have `mounts = []`, and no key marks a component as external.** |
| A launch never expects a component with no `report` | A component with no `report` is never expected, because it gives no reads. |
| Lint does not count a started component with no `report` for the finding on a Check's condition | A started component with no `report` does not count for this finding. |

| Replaces | In |
| --- | --- |
| A component's `report` is the absolute path where its report is exposed | `contexts-components.md` |
| A component with no `name` is a reading error | `contexts-components.md` |
| A component with no `areas` is a reading error | `contexts-components.md` |
| A component whose `areas` names an undeclared area is a reading error | `contexts-components.md` |
| A `report` path that does not start with `/` is a reading error | `contexts-components.md` |
| A component field of the wrong TOML type is a reading error | `contexts-components.md` |
| A `starts` that is not a list of names is a reading error | `contexts-components.md` |
| The run request carries `components`, one entry with `name` and `report` path for each component in the suite's `starts` | `contexts-launches.md` |

| Removed | From | Why |
| --- | --- | --- |
| A component with no `report` is a reading error | `contexts-components.md` | The design makes `report` optional, so a component with no `report` is no error. |
| An `[[area]]` with an empty `mounts` is a reading error | `several-repositories.md` | The design lets any area have `mounts = []` and no longer lists an empty `mounts` as a reading error. |

## Step 7. The term registry and generated vocabulary tables

| Behavior | Quote from the design |
| --- | --- |
| `docs/terms.toml` holds one entry for each row of a "Word" or "Role" table of the design | Each row of a "Word" or "Role" table is one entry of `docs/terms.toml`. |
| An entry of `docs/terms.toml` holds the word, its meaning, its table, its vocabulary where it has one, and its example where the table has an example column | An entry holds the word, its meaning, the table it stands in, its vocabulary where it has one, and its example where the table has an example column. |
| The table under "Three vocabularies" is built from the vocabularies of the registry | The table under "Three vocabularies" is built from the vocabularies of the registry. |
| A test fails when a vocabulary table of the design differs from the registry | It fails when a vocabulary table differs from the registry. |
| Run with `AZIMUTH_WRITE_TERMS=1`, that test writes the tables from the registry | Run with `AZIMUTH_WRITE_TERMS=1`, it writes the tables from the registry instead. |
