# Decision: a suite of the adapter for `cargo test` is one package, an ignored test is skipped, and the adapter is found beside the CLI

Date: 2026-11-29. Decided by: the maintainer.

The maintainer's words, from the request: on a suite being one package: "Yes"; on a marked `#[ignore]` test being reported as `skipped`: "Yes"; on six points of how the adapter is named, found and placed: "Yes"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- A suite of this adapter is one package. It covers the package's library, binary and `tests/` targets, and not its doc tests, because a marker on a doc test cannot be placed. In a workspace each member package with tests is a suite of its own, which the adapter builds with `-p <package>`. `discover` lists those packages.
- A marked test with `#[ignore]` is not run and is reported as `skipped`, the runner's own verdict, so its Check stays owed.
- The project file says `adapter = "azimuth-cargo"`. The core finds a command of that name first in its own version's folder, so that a copy of another version on the `PATH` is never taken.
- `azimuth-cargo --version` prints the version and nothing else. The install line for a missing adapter is the CLI's own, because one script installs both.
- The table of runners the CLI knows gains `cargo test`: a `Cargo.toml` with a `[package]` that has a `tests/` folder or a `#[cfg(test)]` module, the marker form `/// Check: <id>`, and the CLI's install line.
- The adapter starts in its suite's folder, as every adapter does, and each test process runs from its package's folder, as `cargo test` runs it.
- The adapter has no refusal of its own. A build that fails is a report with the build's error.
- Its code is in `adapters/cargo/`, a crate of the workspace marked as not for publishing, linked statically on Linux as the CLI is.
- This settles the point that the note `the-adapter-runs-each-marked-test-as-its-own-process` leaves open: whether a marked test with `#[ignore]` runs.
