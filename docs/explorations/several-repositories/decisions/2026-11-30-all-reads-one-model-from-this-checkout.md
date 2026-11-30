# Decision: `--all` reads one model, from this checkout

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: on these words: "Yes".

The agent's wording, agreed by the maintainer:

- Under `--all`, the command reads one model: this repository's own, or the model checkout that this repository's `.azimuth/checkouts.toml` names. The markers of every repository it reads are checked against that model, and every suite runs under its pin.
- `--all` reads only the repositories that this repository's `.azimuth/checkouts.toml` names. It does not read the `.azimuth/checkouts.toml` of another repository.

Example: `payouts-cli` names `payouts = "../payouts"` and `payouts-deploy = "../payouts-deploy"`. `payouts-deploy` names a different model checkout, `payouts = "../../main/payouts"`. `azimuth lint --all` in `payouts-cli` checks the markers of all three against `../payouts`, and never reads `../../main/payouts`.
