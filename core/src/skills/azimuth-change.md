---
name: azimuth-change
description: "Make one change to a project that Azimuth tracks, from the proposal to the hand over. Use for a change of intent: one that adds, changes or removes a Requirement or a Scenario."
---

# One change with Azimuth

A change has four steps. Stop for a person where a step says so, and go on only when the person
approves. A fix that changes no intent is a branch with no change folder and does not use this text.
The CLI says what is wrong and what to do: when a command reports something, follow its words,
unless a step of this text says that something may remain.

## 1. Proposal

Find the target branch in `azimuth/project.toml`; it is the branch the change will be merged into.
Use the remote-tracking branch as last fetched, or the local branch when there is no remote,
as `<target-branch>` below. Read the day in a clone that has the whole history of the target branch.

Before you write the proposal, move every change folder that already exists on the target branch
into `azimuth/changes/finished/<date>-<name>`. Leave `azimuth/changes/finished/` itself in place;
it is not a change folder. The date is the day the folder arrived on the target branch.
After a fast-forward, use the day of the commit that first brought the folder.
For each folder, substitute its name for `<name>` below. Read the date from git in UTC with
this command, run from the root of the repository; do not type the date:

```sh
if git cat-file -e '<target-branch>:azimuth/changes/<name>' 2>/dev/null; then
  TZ=UTC git log --first-parent --diff-merges=first-parent --no-renames --diff-filter=A --reverse \
    --format=%cd --date=format-local:%Y-%m-%d '<target-branch>' -- 'azimuth/changes/<name>/' |
    head -n 1
fi
```

If the command prints nothing, stop and tell the person; never type a date.

Before you write the proposal, move every initiative folder that stands on the target branch
and whose rows are all finished or deleted into `azimuth/initiatives/finished/<date>-<name>`,
provided nothing stands under "Not cut yet" in its map.
A row is finished when the folder of its change stands on the target branch, in
`azimuth/changes/` or in `azimuth/changes/finished/`.
The date is the day the initiative folder arrived on the target branch.
After a fast-forward, use the day of the commit that first brought the folder.
For each initiative folder, substitute its name for `<name>` below.
Read the date from git in UTC with this command, run from the root of the repository;
do not type the date:

```sh
if git cat-file -e '<target-branch>:azimuth/initiatives/<name>' 2>/dev/null; then
  TZ=UTC git log --first-parent --diff-merges=first-parent --no-renames --diff-filter=A --reverse \
    --format=%cd --date=format-local:%Y-%m-%d '<target-branch>' -- 'azimuth/initiatives/<name>/' |
    head -n 1
fi
```

From here on, `<name>` means the name of this change, rather than the name of an old folder.
The skill `azimuth-initiative` says what a row of the map holds.
An initiative is a folder for work that needs several changes. A change belongs to it when
its map has a row with the change's name. For a change of an initiative, read its row in
`azimuth/initiatives/<initiative>/map.md`, take the name from the row, and look at the rows
it names as to be finished first. For another change, take the request of the person and propose
a name. In both cases, use a name that no change used before.

Read what the row names, not the whole folder. For a change with no initiative, read the request
of the person and `sources/` in the change's own folder when it has one. Ask the person for what
you cannot find there; do not invent it. For a change of an initiative, copy the files the row
names from `azimuth/initiatives/<initiative>/sources/` into `azimuth/changes/<name>/sources/`.
A copy is the whole file, unchanged, under the same path inside `sources/`.
A source says what was asked for and comes from the person or from a snapshot.
Put a source that only this change needs in its `sources/` and nowhere else.
A copy is not touched when a later source replaces it, including in this change's folder
after its proposal was approved.

Write `azimuth/changes/<name>/proposal.md`. It is one page with five parts. Each part stands under a heading of its own, with the part's name:

- Outcome: what somebody can do or observe after the change that they cannot now, in their words.
- Sources: the sources and decision notes the proposal relies on, each named by its path from the
  change folder (for example `sources/decisions/<file>.md`), and which part of each it takes.
  For a source taken from an initiative, name the copy in the change folder.
- Boundary: what the change leaves out, each item with the name of its map row.
- Decisions: what this change settles, each with the alternative it rejects, one line each.
- Approver: who is expected to approve the Scenarios.

The proposal holds no Scenarios, no plan and no completion conditions.
A proposal that does not fit on one page, or has two outcomes, is several changes.
The proposal is not edited after approval, whether at the proposal stop or the Intent stop.

For a change of an initiative whose row turns out to have two outcomes, or whose proposal
will not fit on one page, propose how to cut the row again before the Intent step.
The exploration opens again for that one row.
Before the person agrees, have a fresh reader read the new rows as `azimuth-exploration` says.
Stop. The person reads the findings together with the new cut.
When the person agrees, change the map. The change ends: delete its folder.
The person merges its branch without the change folder,
so the new rows wait in the map for changes of their own. End here.

A change of an initiative has no proposal stop. Write its proposal from the row and go on
to the Intent step.

For a change with no initiative:
Show the proposal. When it would not fit on one page or has two outcomes,
include that fact and this question in what you show at the stop:
one change, or an initiative. Do not stop earlier for it or write one long proposal.
Stop. The person reads and approves the proposal, or chooses an initiative.
When the person chooses one change, that answer approves the proposal as it is.
When the person chooses an initiative, move the change folder's sources into the initiative's
`sources/`, then delete the change folder with its proposal.
The initiative starts from the request. Go on with `azimuth-exploration`.
If the person asks for a change to the proposal, make it and stop again.

## 2. Intent

A capability is a group of Requirements, each a statement of what must hold, about one part of the product.
A capability is a folder under `azimuth/capabilities/`, at any depth.
A mechanism is a folder `azimuth/mechanisms/<name>/`, with the same files as a capability.
A Requirement stands in a capability when it is product intent: it speaks for somebody outside the
system, as they meet it. It stands in a mechanism when it is engineering intent: it speaks for the
components of the system, or for other intent that names the mechanism.
Use the capability or the mechanism whose Requirements the change adds or changes.
In its folder, write the Requirement and its Scenarios, each one concrete case of a Requirement, in `intent.md`,
then the Checks in `verification.md`. A Requirement of a capability and its Scenarios speak about
the system as somebody outside it meets it.
Run `azimuth lint` after each edit of the model.

When a pattern in `azimuth/patterns/` already holds the promise of a Requirement, that Requirement
is a use of the pattern. Under its heading, name the pattern with `Pattern: <name>`. Fill each term
of the pattern with a line `Fill: <term>. <what it is here>`. Add only the prose, the declarations
and the Scenarios that are its own. In `verification.md`, give each Scenario of the pattern a Check
of the use's own, with its own id and its own `Suite:`. A Check with no prose takes the pattern's claim.

A Check states one claim about its Scenario. Write the Check under that Scenario in
`verification.md`. A Check belongs to one suite, a declared group of tests, normally one test project,
and names it on its own line, `Suite: <name>`. The claim does not describe the suite.
Evidence from another suite is another Check under the same Scenario.

A door is where a caller enters the system.
A Check may combine a test through a door of the system and tests of one part of the system in isolation.
Every test that is part of the Check carries its marker. A Check is never made only of isolated tests.
A test through a door is needed once for each place where the part of the system is wired.
Order the claim: through which door the test looks, what each test shows, and last what is not shown.

A journey is one test through several real operations. It may be part of several Checks and
carries the marker of every Check that relies on it. Each such Check's claim names
the stretch of the journey it relies on. Where an operation can be tested alone, the Check
also has a test of that operation alone, still through its door. That is different from testing
a part of the system in isolation.

Every session that writes a plan or code runs `azimuth structure guide <area>...` for the areas
that the change touches, before it starts. In this step, run it before you write the plan.

After the Scenarios and Checks, write `azimuth/changes/<name>/plan.md` when a Requirement the
change adds or changes has a required review. A change with no such Requirement needs no plan.
The declaration `Review: required` in `verification.md` asks for a review. It may stand under the
Requirement, at the top of its capability or of a capability above, or come from its pattern.
The code part of the review asks four questions: whether the roots are complete, whether the code
follows each choice, whether the code does something the Requirement does not ask for, and whether
the code does what each Scenario says.
The plan covers the whole change, also what it builds for a Requirement whose review is not required.
The plan holds proposed choices, units to add, change or delete, and migration steps.
What somebody outside the system can observe belongs in a Scenario, not in the plan. The addresses and
answers between the team's own components are in the plan. Ask:

What data is added or changed, and how does the release before it run beside it?
What do the team's own components promise each other?
Who may do it, and where is that enforced?
How does a refusal reach the caller?
What happens when two requests meet?
What can no longer be deleted?

A question with an answer becomes a proposed choice in the plan. A question with no answer
leaves no line.

When a change finds that a decision holds for several changes, the exploration opens again
for that one decision. Ask it as `azimuth-exploration` says.
For a change with no initiative, choose an open initiative that the work belongs to.
Only when none fits, create one with this change as its first row, as step 4 says for leftovers.
Write the note in the initiative's `sources/decisions/` and add its name to every row it bears on.
A row that the decision makes wrong is changed or deleted in the same commit.
A finished row is not opened again. What the decision asks of it becomes a new row.

Only two kinds of finding may remain at this stop, however many of each:
a Check that this change adds has no marked test, and a marker names a Check that this change
removes. The added Check's test is written in the Build. In the Build, remove the marker of a
Check that this change removes. Its test leaves only when the test carries no other marker.
Clear every other finding and every reading error before the stop, and list the findings that remain.

When `azimuth` is not found, run `~/.azimuth/bin/azimuth` instead, and tell the person that
their shell profile lacks the line `export PATH="$HOME/.azimuth/bin:$PATH"`.

Print `azimuth change diff` beside the model files and the plan when there is one.
It prints ids and classes, not the prose, and does not replace reading the files.

Before any code exists, show `azimuth change diff`, the Scenarios in
`intent.md`, the Checks in `verification.md` and, where needed,
`azimuth/changes/<name>/plan.md`. For a change of an initiative, include the proposal
beside the Scenarios in what the person reads at this stop.
A change that joins an initiative after its proposal stop keeps the approval it got there.
Only a proposal not already approved is approved at this stop.
Stop. The person reads and approves. If the person asks for a change, make it,
bring the plan in step when there is one, and stop again.

## 3. Build

At the start of the Build, run `azimuth structure guide <area>...` for the areas that the change
touches. A session that took over the change after the Intent stop has not read the guide, so it
runs the command again.

A marker enrolls a test in a Check. Put the marker on a test or on a test class, where it enrolls
all tests of the class. In Playwright, put it on a test or on a `describe` group.
A marker on a helper class enrolls nothing.
Use the marker form that the suite declares in `azimuth/project.toml`.

Write the marked tests through a door from the Scenarios before the code. Then write the code.
Tests of one part of the system in isolation need that part of the system: write them after it,
from the Scenario and not from the code.

What a change finds is repaired inside it or becomes a row, by one test:
does it make a Scenario of this change untrue?

- A fault that makes an approved Scenario of this change untrue is repaired inside the change.
- A fault older than the change, outside what the change promises, becomes a row in the map.
- A repair that no test can reach, or half of a wider repair, is a limit named at the hand over
  and a row.

The person may choose otherwise at any stop. Follow the person.

For a Requirement whose review is required, move a proposed choice into `realization.md`
only if the finished code follows it. Write `realization.md` in the folder of the capability, beside
`intent.md`, for such Requirements once the code works, and before the last run of the Build.
For a Requirement of a mechanism, the folder is that of the mechanism.
Repeat the Requirement heading and list its roots and choices with their reasons.
A root marks where the realization of a Requirement starts.
A choice is written `- Choice:` followed by what was chosen, with its reason in the lines under it.
When the code relies on a mechanism, name it in the entry with `Mechanism: <name>`.

Run `azimuth run`, the local lane, until it succeeds and `azimuth status` names nothing that a run
could settle.
Status may still name a review, which this version does not record, a Check that runs only in CI,
or a Check that cannot run here. A note that blocks nothing, such as "the process here differs
from the default", may stay too. A Check that a run here could settle is work of the Build.
This step does not stop for a person unless it opens the exploration again for a decision.

## 4. Hand over

Ask yourself what the change leaves undone.
Evidence that is weak or owed is not a leftover; status already shows it.
The skill `azimuth-initiative` says what each kind of leftover becomes.
If the change leaves something, choose the map before adding rows. For a change of an initiative,
use that initiative's map. For a change with no initiative, use the map of an open initiative
that the work belongs to. Only when none fits, propose a name for the work that the map
will hold, not for the change, and use a name that no initiative used before. In that case,
create `azimuth/initiatives/<name>/map.md`, using that initiative name for `<name>`, with
this change as the first row.
Then add a row for each leftover that the map does not already name.

Run `azimuth run --lane commit`. The commit lane lints first, reads no stored result, runs every
Check, and fails on any Check that is owed.
If it fails, look at why. After exit status 1 from a failed Check or a lint finding, repair what is wrong
in the code, the tests or the model, and run the lane again.
Exit status 2 means the command could not do its job: repair the model's
reading error, the command line or the installation, and run the lane again.
For a Check that cannot run on this machine, repair nothing. Name that Check to the person,
say that the commit lane of CI decides, and go on to the hand over.
Never edit a test or remove a marker to make the lane pass.
Then print `azimuth change diff` and `azimuth status` for the person.

Name every proposed choice the finished code does not follow, and say why.
Name every proposed choice for a Requirement whose review is not required; these stay archived with the plan.
Name what `azimuth status` still names.
Tell the person that a declared review is still owed and is done outside Azimuth.

At this stop, if you added rows to a map, name that map's initiative.
Also name the initiative you chose for a decision note or for leftovers,
including one you created during the change.
The person may choose another initiative or rename the new one before the merge.
If the person does so, make the change and do this hand over again.

Stop. The person merges. The agent merges nothing.
