# The adapter for `cargo test`: behaviors

A row is one observable fact, and a test shows it. This list has no rows of prose. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built, so each such point is a question at the end. This list is built after the lists of execution contexts, because the adapter keeps their contract for `AZIMUTH_CONTEXT` and for reads, and after the list of the second adapter (`2.md`), whose rules of the contract it meets for the third time. The design leaves five points open for this rung. They are not rows and not built here.

Status of this list: written, not yet read by a person.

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

## Building

| Behavior | Quote from the design |
| --- | --- |
| The adapter builds once for the whole launch | **The adapter for `cargo test` builds once and runs each marked test as its own process.** |
| It builds with `cargo test --no-run --message-format=json` | It builds with `cargo test --no-run --message-format=json`, whose messages name each test binary and its target |
| It takes each test binary and its target from the messages of that build | whose messages name each test binary and its target |
| A build that fails is a report with `"build": "failed"` and no tests | A build that fails is a report too, with `"build": "failed"` and no tests. |
| Every Check of a suite whose build failed is owed | The effect is the one of a .NET build that fails: every Check of the suite is owed. |

## Listing

| Behavior | Quote from the design |
| --- | --- |
| The adapter lists each binary with `--list --format terse` | and lists each binary with `--list --format terse` |
| The report lists every marked test of the suite, also the ones not asked for | A report always lists every marked test of the suite, also the ones not asked for. |
| A test that a module marker enrolls is listed as a test of its own | A test is the thing that carries the marker |
| Each test in the report has an outcome of `passed`, `failed`, `skipped` or `not_run`, and a duration | Per test it says `passed`, `failed`, `skipped` or `not_run`, with a duration |
| A marker whose path no binary lists enrolls no test | A marker whose path no binary lists enrolls no test. |
| The adapter reports what happened and judges neither a Check nor a condition | It reports what happened and judges neither a Check nor a condition. |

## Running each test and the pass rule

| Behavior | Quote from the design |
| --- | --- |
| Each marked test runs as the process `<binary> --exact <path>` | It runs each marked test as `<binary> --exact <path>`. |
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
- Whether a marked test with `#[ignore]` runs.
- One process per binary as an option of a suite.
- Whether the adapter's own crates are pinned and checked as the core's four are.
- A context library for Rust.

## Questions for the maintainer

Each is a point the adapter must settle and the design does not. The sentence that comes closest is named.

1. Does the adapter run every marked test, or only the tests of the Check ids asked for? Closest: "It runs each marked test as `<binary> --exact <path>`."
2. What does the report say about a marked test with `#[ignore]`, and does a listed `ignored` test count as `skipped` or `not_run`? Closest: "Open: one process per binary as an option of a suite; whether a marked test with `#[ignore]` runs; a context library for Rust."
3. In which field of the report does the output of a failed test go, and is it cut at some size? Closest: "Anything else is a failure. The test's own output goes to standard error, as the runner's output does for every adapter."
4. Which test targets does the adapter list (library, binaries, integration tests, examples, benches, doc tests), and which packages of a workspace does one suite cover? Closest: "whose messages name each test binary and its target"
5. What is the written form of a path for a test in a nested module, and for a unit test inside a library target? Closest: "It then works out each test's path from the test target and its `mod` declarations."
6. From which folder does each test process run, the suite's folder or the package's? Closest: "An adapter starts in its suite's folder so that each stack finds its own pin."
7. Which cases does this adapter refuse, if any, beyond those the design names for Playwright? The list has no refusal row for lack of a trigger. Closest: "**A refusal is a launch with no report.**"
8. The look before the start finds addresses only in a runner's configuration, and `cargo test` has none. Does the adapter make no look, and does the conformance kit for the look apply to it? Closest: "Each adapter finds only the addresses its own runner's configuration names"
9. What does `azimuth-cargo --version` print, and what is the install line for it that the CLI prints? Closest: "The CLI refuses an adapter whose `--version` differs from its own, and prints the install line."
10. What does the suite's `adapter` line in the project file say for this adapter, how does `azimuth init` recognize a Rust stack, and what is a test project for `discover`? Closest: "**The CLI carries a small table of the runners it knows.**"
11. Does the sample repository gain a real Cargo project that the real adapter runs, as it has a real xUnit project? No row for it, because the design names only the xUnit project. Closest: "Tests of the .NET adapter | one real xUnit project in the sample, run with the real adapter"
12. In which folder of the repository does the adapter's code live, and does its Linux build link statically like the CLI's? Closest: "Its code is in `adapters/playwright/` of the Azimuth repository."
