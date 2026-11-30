# Decision: `azimuth lint --all` lints every repository it can see

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: "The simital question is if we could lint the whole project?"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- Without `--all`, lint checks only the files of its own repository. This replaces "Lint never checks the files of another checkout" in the note `each-repository-lints-its-own-files-against-its-own-areas`.
- `azimuth lint --all` lints, in any repository of the project, this repository and each repository named in `.azimuth/checkouts.toml`, each as its own lint would: its files against its own areas, and its markers against the model.
- Each finding names its repository, and with `--json` it carries the key `repository`. The command ends with status 1 when any repository has a finding.
- A repository of the project with no entry is skipped, and lint prints it as "not read here".

Example: in `payouts`, which names `payouts-cli = "../payouts-cli"`, an agent added `tools/` to `payouts-cli` and placed it in no area. `azimuth lint --all` reports "payouts-cli: tools/ is in no area" and ends with status 1. Plain `azimuth lint` in `payouts` reports nothing.
