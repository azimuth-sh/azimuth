# Decision: `--all` names the repository of each entry

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: on these words: "Yes".

The agent's wording, agreed by the maintainer:

- Under `--all`, each entry of `suites` and of `checks` in the document `run-1` also has `repository`, the name of the repository that plans it, as each finding of `lint-1` does.
- The `file` of a finding is a path from the root of the repository its `repository` names. Without `--all` it stays a path from the root of this repository.
- The text output puts the repository's name before each suite, Check and finding of another repository, as in "payouts-cli: tools/ is in no area".

Example: `azimuth run --all --json` in `payouts` prints the Cargo suite with `"repository": "payouts-cli"`, and each of its Checks with the same key. `azimuth lint --all --json` prints the `tools/` finding with `"repository": "payouts-cli"` and `"file": "tools/"`.
