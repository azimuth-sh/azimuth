# Decision: the adapter for `cargo test` runs several test processes at once, and a release stops on a missing file

Date: 2026-11-29. Decided by: the maintainer.

The maintainer's words, from the request: on the adapter running a launch's processes several at once, capped by `RUST_TEST_THREADS` or else the number of CPUs: "Yes"; on the release script stopping on a missing file of the CLI or of the adapter: "Yes"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- Inside one launch the adapter runs several test processes at once. At most as many run together as `RUST_TEST_THREADS` names, or else as many as the machine has CPUs, as `cargo test` decides its threads. A suite that passes under `cargo test` behaves the same under Azimuth, and a team that needs one test at a time sets `RUST_TEST_THREADS=1`.
- The time limit stays per launch.
- The release script stops and names the file when a binary of the CLI or of the adapter is missing for a target, and nothing is published. The case of the CLI was the behavior of the script before any sentence of the design stated it.
- Rejected: one process after another, which `cargo test` never does; a suite setting for parallel runs, which adds a key to the project file; and a release without the adapter, which would leave every Rust team with nothing to run.
