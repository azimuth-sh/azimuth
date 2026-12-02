# Azimuth

Azimuth lets people direct and review software work at the level of intent, and it shows with evidence how far the code matches that intent.

## Status

Azimuth is being rewritten from its design. The CLI is built and released, and the current version is `0.2.0-alpha.12`.

The CLI keeps the model of Requirements, Scenarios and Checks in the repository. It lints the model, runs the marked tests, and tells which Checks are owed, kept or failed. Everything works locally, with no server and no account.

- The CLI is built for macOS on arm64 and Linux on x86-64. Install it with `curl -fsSL https://azimuth.sh/install | sh`.
- Test adapters run the marked tests: `Azimuth.Xunit` for .NET, `@azimuth-sh/playwright` for Playwright, and `azimuth-cargo` for `cargo test`.
- Context libraries let a test start with chosen conditions: `Azimuth.Context` for .NET and `@azimuth-sh/context` for Node.
- The server and autonomy rungs are designed and not built yet, and so are the increments of the core from the third on.
- The design is [docs/design.md](docs/design.md). It is the single source for the rewrite.
- The earlier implementation is in the history of this repository. The packages published from it as `@azimuth-sh/*` in the `0.1.0-alpha` series receive no fixes.
- Versions of the rewrite start at `0.2.0-alpha.1`.

## License

Apache License 2.0. See [LICENSE](LICENSE).
