# The adapter for `cargo test`: behaviors

A row is one observable fact, and a test shows it. This list has no rows of prose. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built, so each such point would be a question at the end. This list is built after the lists of execution contexts, because the adapter keeps their contract for `AZIMUTH_CONTEXT` and for reads, and after the list of the second adapter (`2.md`), whose rules of the contract it meets for the third time. The design leaves four points open for this rung. They are not rows and not built here.

Status of this list: read and accepted by a person on 2026-11-29. On 2026-11-29 the person agreed to two added rows for two new sentences of the design.

## The marker

| Behavior | Quote from the design |
| --- | --- |
| A test function carries its marker as the doc comment `/// Check: <id>` | a doc comment `/// Check: <id>` on a test function or a module |
| The key in the doc comment is the suite's `marker_key` | **In Rust the marker is a doc comment, `/// <marker_key>: <id>`.** |
| A marker on a test function enrolls that test | It stands on a test function, or on a module, where it means every test inside the module and its nested modules. |
| A marker on a module enrolls every test inside the module | It stands on a test function, or on a module, where it means every test inside the module and its nested modules. |
| A marker on a module enrolls every test inside its nested modules | It stands on a test function, or on a module, where it means every test inside the module and its nested modules. |
| Lint finds the marker line, and the adapter runs the test the marker stands on | Lint finds that line, and the adapter runs the path `holds_a_payout_above_the_limit` of the test target `payouts`. |
| A plain comment line `// Check: <id>` is no marker and enrolls no test | The other candidates were a plain comment line, which the parser drops |

## Finding the item and the path of a test

| Behavior | Quote from the design |
| --- | --- |
| The adapter parses the files and knows the item each marker stands on | Rust's parser keeps a doc comment on the item it documents, so the adapter parses the files and knows the item each marker stands on. |
| It works out each test's path from the test target and the `mod` declarations | It then works out each test's path from the test target and its `mod` declarations. |
| A test function in the file `tests/payouts.rs` has the path of its name in the test target `payouts` | `/// Check: payout-waits-for-review` stands on `fn holds_a_payout_above_the_limit` in `tests/payouts.rs`. |
| The path of a test is the test target and the `mod` declarations it sits under, and the adapter runs that path | It then works out each test's path from the test target and its `mod` declarations. |

## The suite and `discover`

| Behavior | Quote from the design |
| --- | --- |
| A suite is one package | **A suite of the adapter for `cargo test` is one package.** |
| It covers the package's library target | It covers the package's library, binary and `tests/` targets, and not its doc tests |
| It covers the package's binary targets | It covers the package's library, binary and `tests/` targets, and not its doc tests |
| It covers the package's `tests/` targets | It covers the package's library, binary and `tests/` targets, and not its doc tests |
| It covers no doc test | It covers the package's library, binary and `tests/` targets, and not its doc tests, because a marker on a doc test cannot be placed. |
| In a workspace each member package with tests is a suite of its own | In a workspace each member package with tests is a suite of its own |
| The adapter builds a member's suite with `-p <package>` | which the adapter builds with `-p <package>` |
| `discover` lists the member packages that have tests | and `discover` lists those packages |
| Each test process runs from its package's folder | Each test process runs from its package's folder, as `cargo test` runs it. |

## Building

| Behavior | Quote from the design |
| --- | --- |
| The adapter builds once for the whole launch | **The adapter for `cargo test` builds once and runs each marked test as its own process.** |
| It builds with `cargo test --no-run --message-format=json` | It builds with `cargo test --no-run --message-format=json`, whose messages name each test binary and its target |
| It takes each test binary and its target from the messages of that build | whose messages name each test binary and its target |
| A build that fails is a report with `"build": "failed"` and no tests | A build that fails is a report too, with `"build": "failed"` and no tests. |
| Every Check of a suite whose build failed is owed | The effect is the one of a .NET build that fails: every Check of the suite is owed. |

## An ignored test, a build error, no refusal

| Behavior | Quote from the design |
| --- | --- |
| A marked test with `#[ignore]` is not run | A marked test with `#[ignore]` is not run and is reported as `skipped` |
| It is reported as `skipped`, the runner's own verdict | A marked test with `#[ignore]` is not run and is reported as `skipped`, the runner's own verdict, so its Check stays owed. |
| The Check of an ignored test stays owed | so its Check stays owed |
| The adapter has no refusal of its own | The adapter has no refusal of its own |
| A build that fails is a report with the build's error | a build that fails is a report with the build's error |

## Listing

| Behavior | Quote from the design |
| --- | --- |
| The adapter lists each binary with `--list --format terse` | and lists each binary with `--list --format terse` |
| The report lists every marked test of the suite, also the ones not asked for | A report always lists every marked test of the suite, also the ones not asked for. |
| A test that a module marker enrolls is listed as a test of its own | A test is the thing that carries the marker |
| Each test in the report has an outcome of `passed`, `failed`, `skipped` or `not_run`, and a duration | Per test it says `passed`, `failed`, `skipped` or `not_run`, with a duration |
| A marker whose path no binary lists enrolls no test | A marker whose path no binary lists enrolls no test. |
| The adapter reports what happened and judges neither a Check nor a condition | It reports what happened and judges neither a Check nor a condition. |
| `run` builds a suite, lists its tests and runs the ones asked for | `run` builds a suite, lists its tests and runs the ones asked for |
| A marked test not asked for is listed and not run | A report always lists every marked test of the suite, also the ones not asked for. |

## Running each test and the pass rule

| Behavior | Quote from the design |
| --- | --- |
| Each marked test runs as the process `<binary> --exact <path>` | It runs each marked test as `<binary> --exact <path>`. |
| Several test processes run at once, at most as many as `RUST_TEST_THREADS` names, or else as many as the machine has CPUs | It runs several of these processes at once, at most as many as `RUST_TEST_THREADS` names, or else as many as the machine has CPUs, as `cargo test` decides its threads. |
| The test passed when its process exits 0 and its summary says that exactly one test passed | The test passed when the process exits 0 and its summary says that exactly one test passed. |
| A process that exits 0 with a summary of no test passed is a failure | Anything else is a failure. The test's own output goes to standard error, as the runner's output does for every adapter. |
| A process that exits with a status other than 0 is a failure | Anything else is a failure. The test's own output goes to standard error, as the runner's output does for every adapter. |
| The output of a failed test goes to standard error | Anything else is a failure. The test's own output goes to standard error, as the runner's output does for every adapter. |
| A test that fails is run once, and its first attempt is what the report says | **An adapter reports the first attempt of each test and turns the runner's own retries off.** |
| The report is one document on standard output, and the output of the processes goes to standard error | one JSON document on its standard output. The runner's own output goes to standard error |
| The adapter ends with status 0 when it wrote a report, also when tests failed | 0 when a report was written, also when tests failed. |
| Status other than 0 means the launch crashed | Anything else means the launch crashed |
| The adapter reports its version, which is stored with each result | The adapter reports its version, which is stored with each result. |

## `AZIMUTH_CONTEXT`, `AZIMUTH_READS` and the reads

| Behavior | Quote from the design |
| --- | --- |
| Every test process gets the launch's `AZIMUTH_CONTEXT` | Every process gets the launch's `AZIMUTH_CONTEXT` and `AZIMUTH_READS`. |
| Every test process gets the launch's `AZIMUTH_READS` | Every process gets the launch's `AZIMUTH_CONTEXT` and `AZIMUTH_READS`. |
| A launch with no condition gives its processes `{}`, replacing any inherited variable | A launch with no condition gets `{}`, replacing any inherited variable, and expects no component report. |
| The adapter sets no key that the condition does not state | Azimuth sets no unstated key. |
| The adapter creates the folder and `components.json` as the xUnit adapter does | The adapter creates the folder and `components.json` as the xUnit adapter does, and collects the reads after the last process ends. |
| `components.json` lists the request's components with their names and report paths | writes there a file `components.json` that lists the request's components with their names and report paths |
| The folder is empty when the launch starts | For each launch it creates an empty folder, names it in `AZIMUTH_READS` |
| One folder serves the whole launch, and every test process names the same one | For each launch it creates an empty folder, names it in `AZIMUTH_READS` |
| The adapter collects the reads after the last process ends | and collects the reads after the last process ends |
| Every read it finds goes into the report's `components` | After the runner ends, the adapter puts every read it finds into the report's `components`. |
| The reads of several test processes are all collected | Every host built under an expected component contributes two reads, including several hosts in one suite. |
| A read is a file with `name`, `phase` and either `report` or `error`, and the adapter passes it on as written | The code writes each read as its own JSON file in that folder, with `name`, `phase` and either `report` or `error`. |
| A read of a host inside a test process has the phase `built` or `disposing` | The phases are `start` and `stop` for a component in its own process, and `built` and `disposing` for a host inside the test process. |
| A file in the folder that is not a read makes the launch `crashed`, and the adapter names the file | A file in the folder that is not a read, because it is not JSON or has no `name` or `phase`, makes the launch `crashed`, and the adapter names the file. |
| The report lists each component collected under the name that the request gave | The report gains `components`, a list with the expected `name` and `reads` for each component collected. |
| A variable that a test sets for its own plumbing is no key of the product | A variable that a test sets for its own plumbing, such as the address of a stand-in, is no key of the product. |
| The adapter looks at no address before the start | No adapter looks at its address before the start, because no runner configuration names it |
| A cargo suite has no address known before the start, so the adapter makes no look | an adapter looks at each address of a component in `starts` that is known before the start |

## Time limits and the stop

| Behavior | Quote from the design |
| --- | --- |
| The adapter starts one process per test inside one launch | The adapter for `cargo test` starts one process per test inside one launch |
| The limit counts from the start of the adapter to its exit, so the build counts | The clock is wall time from the start of the adapter to its exit, so it includes the build. |
| The one limit covers every test process of the launch | The adapter for `cargo test` starts one process per test inside one launch |
| The adapter is not told the limit | The adapter is not told the number, and the runner's own limits stay the runner's business. |
| An adapter that is asked to stop writes no report and exits | An adapter has one duty: when it is asked to stop, it writes no report and exits. |
| A test process that is running when the stop comes is gone after the stop, with no help from the adapter | It passes the signal on to nobody, because every process of the group already has it. |
| A launch that timed out gives no result for any Check, also for tests that had finished | A launch that timed out gives no result for any of its Checks, also for tests that had finished, as for a launch that crashed. |

## The version of the adapter against the CLI

| Behavior | Quote from the design |
| --- | --- |
| The adapter is a binary of the CLI's own release | It is a binary on the CLI's own release |
| The CLI starts the adapter from the folder of the CLI's own version | the install script puts it in the folder of the CLI's version, and the CLI starts it from there |
| The CLI refuses an adapter whose `--version` differs from its own | The CLI refuses an adapter whose `--version` differs from its own, and prints the install line. |
| When it refuses, the CLI prints the install line | The CLI refuses an adapter whose `--version` differs from its own, and prints the install line. |
| The adapter takes the CLI's pin and has no pin of its own | Cargo has no tool manifest inside a repository, so the adapter takes the CLI's pin. |

## The command and the table of runners

| Behavior | Quote from the design |
| --- | --- |
| The project file's line for this adapter is `azimuth-cargo` | **The adapter for `cargo test` is the binary `azimuth-cargo`, and the project file says `azimuth-cargo`.** |
| The core finds the command first in its own version's folder | The core finds a command of that name first in its own version's folder |
| A copy of another version on the `PATH` is never taken | so that a copy of another version on the `PATH` is never taken |
| `azimuth-cargo --version` prints the version and nothing else | `azimuth-cargo --version` prints the version and nothing else. |
| Init recognizes the stack by a `Cargo.toml` with a `[package]` that has a `tests/` folder or a `#[cfg(test)]` module | a `Cargo.toml` with a `[package]` that has a `tests/` folder or a `#[cfg(test)]` module |
| The marker form in the table is `/// Check: <id>` | `/// Check: <id>` |
| The command and install line in the table are `azimuth-cargo` and the CLI's own install line | `azimuth-cargo`, and the CLI's own install line, because one script installs both |

## The release and the install script

| Behavior | Quote from the design |
| --- | --- |
| A release holds `azimuth-cargo-<version>-<target>` for the targets of the CLI | `azimuth-cargo-<version>-<target>` for the same targets, with its sum in the same `SHA256SUMS` |
| Its sum is in the same `SHA256SUMS` as the CLI's | `azimuth-cargo-<version>-<target>` for the same targets, with its sum in the same `SHA256SUMS` |
| The release workflow builds the adapter for the same targets as the CLI | built for the same targets as the CLI, and attached to the same release, with its sum in the same file |
| The workflow attaches it to the same release, with its sum in the same file | built for the same targets as the CLI, and attached to the same release, with its sum in the same file |
| The adapter is on the draft release with every other file | a draft with every file attached |
| The workflow sends the adapter to no registry | except the adapter for `cargo test`, which is a binary on the release |
| Its crate is marked as not for publishing, so `cargo publish` refuses it | it is published only as binaries on the release. Its crate is marked as not for publishing, so `cargo publish` refuses it |
| The install script verifies both downloads before it moves the link | the script verifies both the CLI and the adapter for `cargo test` before it moves the link |
| When either download fails, the install changes nothing | When either fails, the install changes nothing |
| The script puts the adapter in `~/.azimuth/versions/<version>/azimuth-cargo` | `~/.azimuth/versions/<version>/azimuth-cargo`, beside the CLI of the same version |
| When a binary of the CLI or of the adapter is missing for a target, the release script stops, names the file, and publishes nothing | the release script stops and names the file when a binary of the CLI or of the adapter for `cargo test` is missing for a target, and nothing is published |

## Where the code is, and the sample

| Behavior | Quote from the design |
| --- | --- |
| Its code is in `adapters/cargo/` of the Azimuth repository | Its code is in `adapters/cargo/` of the Azimuth repository |
| It is a crate of the workspace marked as not for publishing | a crate of the workspace marked as not for publishing |
| Its Linux binary is linked statically as the CLI's is | its Linux binary is linked statically as the CLI's is |
| The sample holds one small real Cargo package, run with the real adapter | one small real Cargo package in the sample, run with the real adapter |
| That package needs only Rust | It needs only Rust, which every machine that builds Azimuth has |

## The conformance kit

| Behavior | Quote from the design |
| --- | --- |
| A fixture test that must fail is reported `failed` | Small fixture projects with known answers, such as a test that must fail and a marker that must be listed. |
| A fixture marker that must be listed is listed | Small fixture projects with known answers, such as a test that must fail and a marker that must be listed. |
| A fixture that cannot be built gives `"build": "failed"` and no tests | A build that fails is a report too, with `"build": "failed"` and no tests. |
| A fixture with a test passed under a condition gives the reads of its components in the report | The report gains `components`, a list with the expected `name` and `reads` for each component collected. |

## Points the rung does not build

The design marks these as open. The adapter takes no side on them, and no test is written for them.

- Whether the adapter follows `#[path]` on a `mod` declaration and modules that a macro generates, or reports a marker there as one it cannot place.
- One process per binary as an option of a suite.
- Whether the adapter's own crates are pinned and checked as the core's four are.
- A context library for Rust.

## Questions for the maintainer

None remain. The maintainer answered the twelve of the first draft, and the design now states the answers.
