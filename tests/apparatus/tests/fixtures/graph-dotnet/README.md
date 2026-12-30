# Payouts, for the tests of the .NET graph builder

An invented product. `api` stands at the root and offers routes, `Payouts.Domain` is a library in
an area of its own, which no component lists, and `api` and `worker` both use it. `worker` is a
program of its own, and `shared/` lies in no area. The tests of `graph_builder_dotnet.rs` copy this
folder into a repository of its own. It stands outside `tests/sample/`, so that no other test
compiles it or lists its xUnit project.
