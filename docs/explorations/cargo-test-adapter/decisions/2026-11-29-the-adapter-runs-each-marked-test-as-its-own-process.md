# Decision: the adapter builds with plain `cargo` and runs each marked test as its own process

Date: 2026-11-29. Decided by: the maintainer.

The maintainer's words, from the request: "I think so. Do you see better options?"; on that way standing, with one process per test binary left as a possible later option of the suite: "Yes"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- The adapter needs nothing beyond the Rust toolchain the repository pins.
- It builds the suite once with `cargo test --no-run --message-format=json`. Cargo's JSON messages are stable, and they name each test binary and its target.
- It lists each binary with `--list --format terse`, and reports every marker whose path no binary lists, as a marker that enrolls no test.
- It runs each marked test as `<binary> --exact <path>`. The test passed when the process exits 0 and its summary says exactly one test passed. Anything else is a failure, and the output is kept for the report.
- One process per test lets a time limit stop and name the test that hung.
- Rejected: requiring `cargo-nextest`, a second tool every team would install and pin; libtest's JSON, which needs an unstable compiler flag; and one process per binary as the only way, because it reads each result from text meant for people.

Not decided: whether one process per binary becomes an option of the suite, for tests that share an expensive setup; and whether a marked test with `#[ignore]` runs or is reported as not run.
