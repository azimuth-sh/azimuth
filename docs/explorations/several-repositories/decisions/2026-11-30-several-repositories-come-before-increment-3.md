# Decision: projects of several repositories come before increment 3

Date: 2026-11-30. Decided by: the maintainer.

The maintainer's words, from the request: on this change standing on the ladder of increments as "Before 3", after the adapter for `cargo test`: "Yes. So can we implement it now?"; on these words: "Yes".

The agent's wording, agreed by the maintainer:

- Projects of several repositories, with areas split inside a repository, are built after the adapter for `cargo test` and before increment 3.
- A command-line tool written in Rust, kept in a repository of its own, joins a project that Azimuth already tracks as its second repository. That work pulls this change, as it pulled the adapter for `cargo test`.
- The design gains a row "Before 3: projects of several repositories" in the table of increments, after the row of the adapter for `cargo test`.
- The cost: increment 3 waits once more.
