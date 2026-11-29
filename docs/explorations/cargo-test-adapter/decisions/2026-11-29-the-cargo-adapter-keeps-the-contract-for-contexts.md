# Decision: the adapter for `cargo test` passes the context to every test process and collects the reads of components as the xUnit adapter does

Date: 2026-11-29. Decided by: the maintainer.

The maintainer's words, from the request: "Isn't [the tool] a component with the settings as env vars? Or should a component be long-running?"; on the agent's option A′: "Yes, A′"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- A launch of this adapter is one run of the adapter, which starts one process per marked test. Each process gets the launch's `AZIMUTH_CONTEXT`.
- For each launch the adapter creates an empty folder, names it in `AZIMUTH_READS` to every test process, and writes there `components.json`, which lists the request's components, as the xUnit adapter does. The code of a test that builds or starts a component writes each read there as its own file. After the last process ends, the adapter puts every read it finds into the report's `components`, under the same rules as the xUnit adapter.
- So the adapter keeps one contract with the others, and its conformance kit has the same cases.
- A component need not run for long. It must give a report through the context library of its stack. Variables that a suite's tests set for their own plumbing, such as the address of a stand-in, are not keys of the product and need no component.
- Rejected: refusing a request that lists a component, because the adapter would be the one exception to the contract; and a declared command that starts components before the tests, which no work needs yet.
- This settles the point that the note `the-cargo-adapter-comes-before-increment-3` leaves open: how the adapter passes an execution context's values to a test process.

Not decided: a context library for Rust, and how a component that lives for one short command would report.
