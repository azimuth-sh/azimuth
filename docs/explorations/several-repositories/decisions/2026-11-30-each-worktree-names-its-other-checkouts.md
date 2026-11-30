# Decision: each worktree names its other checkouts

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: on each worktree naming its other checkouts in `.azimuth/checkouts.toml`, written by a person or an agent, in these words: "Yes".

The agent's wording, agreed by the maintainer:

- A worktree may hold `.azimuth/checkouts.toml`, untracked, which maps a repository name to the folder of a local checkout of it. A relative path is counted from the worktree's root.
- A repository other than the model repository needs the model repository's entry. Without it, every command except `azimuth init` and `--version` stops and prints the line to add.
- An entry for another repository is optional. Without it, the Checks of that repository's suites are listed as living there and not read here, and status says so.
- An entry whose folder's `repository.toml` names another repository, or another model repository, is an error that names both.
- Only a person or an agent writes the file. The CLI never guesses a folder.

Example: a worktree of `payouts-cli` holds `payouts = "../payouts"`. Without that line, `azimuth lint` stops and prints `payouts = "<the folder of a checkout of payouts>"`, to be written into `.azimuth/checkouts.toml`.
