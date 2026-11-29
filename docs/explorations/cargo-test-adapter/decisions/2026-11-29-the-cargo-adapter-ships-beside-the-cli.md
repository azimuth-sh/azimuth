# Decision: the adapter for `cargo test` ships as a binary on the CLI's own release and is installed beside it

Date: 2026-11-29. Decided by: the maintainer.

The maintainer's words, from the request: "Why not B?"; after the agent named B's three costs: "A, agreed"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- The adapter is a binary, `azimuth-cargo`. The release workflow builds it with the CLI, for the same targets, and attaches `azimuth-cargo-<version>-<target>` to the same GitHub release, with its sum in the same `SHA256SUMS`.
- The install script installs it beside the CLI, in `~/.azimuth/versions/<version>/`, with the same checks, and leaves nothing behind when either download fails.
- The CLI starts the adapter from its own version's folder, so the pin in `azimuth/project.toml` pins the adapter too. The CLI refuses an adapter whose `--version` differs from its own, and prints the install line.
- The adapter goes to no registry. This settles the open point "how it reaches a team" for a Rust adapter, and makes an exception to the rule that an adapter goes to the registry of its stack.
- Rejected: a crate on crates.io, because `cargo install` keeps one version per machine, builds from source on every machine and run, and adds a party to the release path; and installing it only for projects that declare a suite run by `cargo test`, because adding such a suite later would need the script run again.

Not decided: whether the adapter's own parsing crates are pinned and checked as the core's four are.
