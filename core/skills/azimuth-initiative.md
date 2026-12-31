---
name: azimuth-initiative
description: "The form of an initiative: which files it leaves, where they stand, and what `initiative.md`, `decisions.md` and a row of the map hold."
---

# The form of an initiative

The word "initiative" names the work, not the talk.
Exploring is how a person and an agent work an initiative out, and it leaves nothing in the tree of its own.
An initiative plans its work in its map, `map.md`.
Each row of the map is one change, or one child initiative.
Only work of several changes, or work whose size is not known yet, needs an initiative.
An initiative whose cut gives one row stays an initiative, and ends when that row finishes.
A change belongs to an initiative only when its map lists the change's name.
The proposal does not have to say anything about that membership.
An initiative can be born late.
Its first row is then the change that created it.
Its `initiative.md` starts with a request that the agent writes for the work its rows hold,
not for the change.
The person reads it at the hand over, together with the initiative's name.
Its `decisions.md` starts empty.
Initiatives live in the repository that holds the model.

## The folder

An initiative is the folder `azimuth/initiatives/<name>/`, with `initiative.md`, `decisions.md`,
`map.md` and `sources/`.
A child initiative stands there too, whatever its depth, and never inside the folder of its parent.
The initiative is the pool from which a change copies what its row names.
Use `azimuth-change` for writing a proposal and copying into the change folder.

An initiative ends when every row is finished or deleted.
The map also has a part "Not cut yet", with one line for each piece of the work that is not understood yet.
Such a line keeps the initiative open, until it is cut into rows or dropped
with a line in `decisions.md` that says why.
The next change moves its folder to `azimuth/initiatives/finished/<date>-<name>/`.
The date is the day the initiative folder arrived on the target branch.
Use `azimuth-change` for that move and for reading the date from git.

## `initiative.md`

`initiative.md` holds the current analysis.
It starts with the request, which says what the person wants, in words that the person agreed to.
Then it holds the capabilities and the design in sections.
Each `##` or `###` heading is the short name of its section and its address.
No two headings of the file are the same.
A decision that holds for several changes stands in a section, with its history in `decisions.md`,
and not in a proposal.
A section carries no line that says who agreed to it.
`initiative.md` binds nobody.
When an approved Scenario differs from it, the Scenario holds, and nobody has to correct the initiative.

## `decisions.md`

`decisions.md` is a log that only grows.
Nobody edits a line in it, and a correction is a new line.
It has one heading for each day, `## <date>, agreed by <person>`, and one line for each decision
under that heading.
A line names the section of `initiative.md` that the decision changed, says the decision in a few
words and names what it replaces.

```text
## 2026-11-19, agreed by the project owner
- Sending: deploy after each merge; replaces "deploy only after all changes".
- Partner keys: a key belongs to a partner, not to a user; new.
```

A decision changes a section of `initiative.md` and adds a line to `decisions.md` in the same commit.
A change never copies `decisions.md`, and a proposal never cites it.
`decisions.md` stays with the initiative, also in `initiatives/finished/`.

## Snapshots

An initiative's `sources/` holds only snapshots of outside pages.
The request stands in `initiative.md`, or in the Outcome of a change with no initiative.
The decisions stand in `initiative.md` and `decisions.md`.
One snapshot is one file in `sources/`, with its address, version and date at the top.
A snapshot is never edited.
A newer version of the page comes in as a new snapshot.
A person, or an agent with a connector, takes the snapshot.
Azimuth downloads nothing.
A snapshot that several changes need is first taken into the initiative's `sources/`.
A snapshot that only one change needs is taken into the folder of that change and nowhere else.

## The map

The map is in `map.md`.
Every row has the columns "Change or initiative", "Takes from" and "After".
A row names the sections of `initiative.md` and the snapshots that its change takes,
and which rows must be finished first.
A row carries the name its change will get, as a plain change name.
A row may name a child initiative instead, at any depth.
Its first column then holds `initiative <name>`.
Only a row that names a child initiative, and work under another model, get a prefixed row.

For an invented payouts product, the table shows the form only.
It is not a split of any real work.

| Change or initiative | Takes from | After |
| --- | --- | --- |
| api-keys | initiative, "Partner keys" | |
| partner-routes-v1 | initiative, "Partner routes" | api-keys |
| initiative partner-onboarding | initiative, "Onboarding" | api-keys |

Nobody types the state of a row.
Until a command computes it, the agent reads the state from the target branch.
A row is finished when the folder of its change stands there, in `azimuth/changes/` or in
`azimuth/changes/finished/`.
A change folder reaches the target branch only through its merge, and the next change moves it into `finished/`, so a folder still in `azimuth/changes/` there is finished too.
A row that names a child is finished when the child's folder stands under
`azimuth/initiatives/finished/` on the target branch.
A parent therefore finishes only after its whole subtree.
A deleted row is gone from the map.
"After" names the rows that must be finished first.
It is the only ordering.

The map is edited freely, in ordinary commits.
An initiative is never approved.
A person approves each proposal at its own stop or, for a change of an initiative,
at the Intent stop.
A row may exist with no change behind it for as long as needed.

The map has a part "Not cut yet", which names in one line each piece of the work
that is not understood yet.

A row cites a section of `initiative.md` by its heading.
Whoever writes a section of `initiative.md` adds its heading to every row it bears on,
in the same commit.
After its names, a row may say in one line which part of a snapshot its change takes, or what the
work is when no section says it.
A decision is never written only in a row.
A row is deleted only in a commit that adds a line to `decisions.md` saying why.

## Child initiatives

A part of the work that needs several changes of its own is a child initiative.
The child is an initiative like any other, with its own map.
The parent's row is the only link.
The child's files do not name the parent.
A child finds its parent as the initiative whose map has the row `initiative <name>` with the child's own name.
A deleted row leaves the child as an initiative with no parent.

A child starts by copying the snapshots that its row names into its own `sources/`.
Never copy `initiative.md` or `decisions.md` into a child.
The child reads the sections of its parent's `initiative.md` that its row names, where they stand.
The parent cannot finish while the child's row is unfinished, so its `initiative.md` is always there.
For example, `partner-payouts-v2` copies `partner-terms.md` from `partner-platform`,
and reads the section "Payouts v2" in the `initiative.md` of `partner-platform`.
The child then writes its own request at the top of its `initiative.md`, for its part of the work.
`azimuth lint` compares every file in the child's `sources/` with the file under the same path
in the parent's `sources/`.

Where the parent and the child say different things, neither wins.
The model is the only truth.
The parent's sections record the thinking when the child was cut, and nobody has to correct the parent.

In "After", name a child as in its first column, `initiative <name>`.
A row after a child waits until the child is finished.
No change of a child starts before the rows in the child's own "After" are finished.
Rows in two maps that name one child are a lint finding, because a child copies from one parent.
A child with no folder yet is not started.

## Leftovers

Every leftover of a change is a row in the map.
The model never holds a promise.
Work not started gets a row.
A release toggle to remove gets a row.
The contract half of an expand and contract migration gets a row.
A Scenario that is wanted and not built goes into `initiative.md` and a row, not into the model.
Evidence that is weak or owed gets no row, because status already shows it.
