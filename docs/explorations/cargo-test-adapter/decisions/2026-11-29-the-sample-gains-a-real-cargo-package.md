# Decision: the sample repository gains one small real Cargo package, run with the real adapter for `cargo test`

Date: 2026-11-29. Decided by: the maintainer.

The maintainer's words, from the request: on the sample gaining one small real Cargo package, run with the real adapter: "Yes"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- The sample holds one small Cargo package whose marked tests cover a pass, a failure, a test with `#[ignore]`, a marker on a module, and a test that writes a read of a component into `AZIMUTH_READS`.
- A few end-to-end tests of Azimuth run the CLI on it with the real adapter, because the adapter contract is proven only when a real runner sits behind it.
- It needs only Rust, which every machine that builds Azimuth has.
- Rejected: only the fixtures of the conformance kit, because the CLI would never run the adapter end to end; and no sample at all.
