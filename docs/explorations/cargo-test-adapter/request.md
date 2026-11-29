# Request: the adapter for `cargo test`

Date: 2026-11-29. Asked by: the maintainer.

The request came up while a project planned a command-line tool written in Rust whose tests must
stand as evidence in Azimuth, in a project that Azimuth already tracks. Words in brackets replace
names of that project.

The maintainer's words, in the order they were said:

- "Then could we implement [the adapter for `cargo test`] and the first [change of the project] in parallel?"
- Asked how tests in Rust work and how the project's tool should be tested: "Tell me how tests in Rust work and what mechanism would you propose for [the tool's] testing?"
- On starting the design change for the adapter, beginning with how a Rust test carries its marker: "Yes"
- On a Rust test carrying its marker as a doc comment, `/// Check: <id>`, on a test function or a module: "Yes"
- On the words of the note `a-rust-test-carries-its-marker-as-a-doc-comment`: "Yes"
- On the adapter using plain `cargo`, building once with `cargo test --no-run --message-format=json` and running each marked test as its own process with `--exact`: "I think so. Do you see better options?"
- On that way standing, with one process per test binary left as a possible later option of the suite: "Yes"
- On the words of the note `the-adapter-runs-each-marked-test-as-its-own-process`: "Yes"
- On the adapter shipping as a binary on the CLI's own GitHub release, installed by the same script at the same version: "Why not B?" (B: a crate on crates.io, installed with `cargo install`)
- After the agent named B's three costs: one version per machine, a build from source on every machine and CI run, and a new party in the release path: "A, agreed"
- On the words of the note `the-cargo-adapter-ships-beside-the-cli`: "Yes"
- On the adapter for `cargo test` being a rung of its own before increment 3, with increment 3 then changing three adapters: "Yes"
- On the words of the note `the-cargo-adapter-comes-before-increment-3`: "Yes"
- On the adapter passing `AZIMUTH_CONTEXT` to each test process and refusing a request that lists a component: "Isn't [the tool] a component with the settings as env vars? Or should a component be long-running?"
- After the agent answered that a component need not be long-running but must give a report through its stack's context library, and that the tool's test variables are not keys a Scenario states, and offered instead to give the tests an `AZIMUTH_READS` folder per launch as the xUnit adapter does: "Yes, A′"
- On the words of the note `the-cargo-adapter-keeps-the-contract-for-contexts`: "Yes"
- On the fourteen edits of `docs/design.md` that the agent drafted from the five notes: "Yes"
- After the documents test showed that the accepted release list quotes five replaced rows, on keeping those rows and adding rows of the adapter beside them: "Yes, A"
- On correcting the design's sentence on a failed test's output to standard error, and the list's row with it: "Yes"
- On a suite of this adapter being one package, covering its library, binary and `tests/` targets without doc tests, with one suite per workspace member: "Yes"
- On a marked `#[ignore]` test being reported as `skipped`, without running it: "Yes"
- On six points of how the adapter is named, found and placed (the project-file line `azimuth-cargo` found first in the CLI's own version folder, `--version` and the CLI's install line, the table of known runners, each test process run from its package's folder, no refusal of its own, the code in `adapters/cargo/`): "Yes"
- On the note `a-cargo-suite-is-a-package-and-the-adapter-is-found-beside-the-cli` and three edits of `docs/design.md` for it: "Yes"
- On the sample gaining one small real Cargo package, run with the real adapter: "Yes"
- On the words of the note `the-sample-gains-a-real-cargo-package` and its row in `docs/design.md`: "Yes"
- After reading the list of behaviors `docs/increments/cargo-test-adapter.md`: "The list stands"
- On the changed assertions in older tests of the release and the install script, with the test's name fixed to match: "Yes"
- On the adapter running a launch's processes several at once, capped by `RUST_TEST_THREADS` or else the number of CPUs: "Yes"
- On the release script stopping on a missing file of the CLI or of the adapter, with the row "A missing file" in the design: "Yes"
- On the words of the note `the-cargo-adapter-runs-processes-at-once-and-a-release-needs-every-file` and its two edits of `docs/design.md`: "Yes"

This repository is built without Azimuth (`AGENTS.md`), so the exploration keeps its records in
`docs/explorations/cargo-test-adapter/` and not in `azimuth/initiatives/`. What it decides becomes
a change of `docs/design.md`, then a list of behaviors, as `AGENTS.md` says.

What the design says today:

- "Open until a Rust adapter is built: how it reaches a team. Cargo has no tool manifest inside a
  repository, so the pin needs an answer there. The adapter is a crate of its own, and the rule
  that the CLI goes to no registry does not decide its channel."
- The table of markers names xUnit, Jest, Playwright, pytest and commands, and no form for Rust.
- "The cost. One more adapter, for `cargo test`, which serves the core and the server, because
  both are written in Rust."
