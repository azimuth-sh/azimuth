# Decision: the adapter for `cargo test` is a rung of its own before increment 3

Date: 2026-11-29. Decided by: the maintainer.

The maintainer's words, from the request: on the adapter for `cargo test` being a rung of its own before increment 3, with increment 3 then changing three adapters: "Yes"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- The adapter for `cargo test` is built after execution contexts and before increment 3, as a rung of its own with its own list of behaviors.
- The real work that pulls it is a command-line tool written in Rust, in a project that Azimuth already tracks, whose Checks are marked Rust tests.
- It is a third runner behind the adapter contract, so the contract is tested once more before increment 3 changes it.
- Increment 3 then changes the report of three adapters. Its accepted list gains what the third adapter needs, by a change that a person accepts, when increment 3 starts.
- The adapter applies an execution context to its launches as the other adapters do.
- When Azimuth comes under Azimuth after increment 4, it uses this adapter, and no other adapter for `cargo test` is built.
- Rejected: after increment 3, because the tool's rows would wait for all of it; and after increment 4, as the design placed it, because the tool would be built without evidence until then.

Not decided: how the adapter passes an execution context's values to a test process.
