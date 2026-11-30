# Decision: the CLI reads each checkout as it is and says what it read

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: "So for a multi-repo change we would create a folder and create each repo worktree in it and it would work as long as we have relative paths in checkouts.toml?"; on the CLI reading each checkout as it is and printing what it read, in these words: "Yes".

The agent's wording, agreed by the maintainer:

- The CLI reads the files of each other checkout as they are in its folder, committed or not.
- Lint, run and status print one line for each repository read: its name, its folder, its branch, or its commit on a detached head, and "uncommitted changes" when it has them.
- When this repository is on a branch that the other checkout's clone also has, and that checkout is on another branch, the line says so. It is not a finding.

Example: in `payouts-cli` on the branch `instant-payouts`, lint prints "payouts: ../payouts, branch main, while a branch instant-payouts exists there". The marker of a new Check then names a Check that this model does not have, and the line explains why.

Example: a change across both repositories is a folder that holds a worktree of each, on the change's branch. The worktree of `payouts-cli` holds `payouts = "../payouts"` in `.azimuth/checkouts.toml`, and the next change's folder of the same shape takes the same line.
