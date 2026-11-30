# Decision: `azimuth run --all` runs every repository it can see

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: "How would `azimuth run` work?"; "Could we to run all suites of all repos with one command?"; on a flag `azimuth run --all`: "Yes"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- Without `--all`, `azimuth run` plans and runs only the Checks of the areas of its own repository, as before.
- `azimuth run --all` runs, in any repository of the project, the Checks that this repository plans and the Checks that each repository named in `.azimuth/checkouts.toml` plans, each in its own repository's folders, under the pin of the model.
- Each result goes into the local store of the repository that plans its Check, so status in either repository sees it.
- A repository of the project with no entry is skipped, and the run prints it as "not read here".
- `--all` belongs to the local lane. `--lane commit` with `--all` is a wrong argument and ends with status 2, because the commit lane judges one repository.
- While the fingerprint is coarse, the inputs of a Check are its claim and every file of the repository its suite lives in. A file of another repository is not an input until a build record names it.
- Status reads the results of another repository from that repository's local store when an entry of `.azimuth/checkouts.toml` names its checkout.

Example: a folder holds worktrees of `payouts` and `payouts-cli` on the branch `instant-payouts`, and `payouts` names `payouts-cli = "../payouts-cli"`. `azimuth run --all` in `payouts` runs its xUnit suites and the Cargo suite of `payouts-cli`, keeps each result in its own repository's store, and status in either worktree shows both.
