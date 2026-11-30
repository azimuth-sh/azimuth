# Decision: a code repository checks out the model in its own CI

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: "Would A work for a real-life microservices project where a team works with a bunch of microservices with no access to other?"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- A CI job in a repository other than the model repository checks out the model repository beside its own checkout before it installs Azimuth: on the branch of the same name when the model repository has one, and on the model repository's target otherwise.
- The job writes the model repository's line into `.azimuth/checkouts.toml`, then runs the install line and `azimuth run --lane commit`, as the job of the model repository does.
- Where the CI cannot read the model repository by default, it gets a read-only credential of the host, kept as a secret of the code repository. Azimuth reads no credential.
- Azimuth ships no action or job for this. The design shows the steps for GitHub Actions.

Example: a pull request of `payouts-cli` from the branch `instant-payouts` checks out `payouts` on `instant-payouts`. After `payouts` merges that branch and deletes it, a new run of the job checks out `main` of `payouts`.
