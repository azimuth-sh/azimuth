# Payouts, for the tests of the .NET graph builder

An invented product. `api` stands at the root and offers routes, `Payouts.Domain` is a library of
the component `api` in an area of its own, `worker` is a program of its own, and `shared/` lies in
no area. The tests of `graph_builder_dotnet.rs` copy this folder into a repository of its own. It
stands outside `tests/sample/`, so that no other test compiles it or lists its xUnit project.
