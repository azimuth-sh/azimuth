# alpha.14, the Rust graph builder: behaviors

A row is of one of two kinds. A row of behavior is one observable fact, and a test shows it. A row of prose says what a text tells its reader; its section begins with the words "Rows of prose", and no test reads the words of the text for it. The second cell is copied exactly from `docs/design.md`. A plain test fails when a quoted sentence is no longer in that file. A behavior with no sentence to quote is not built and has no row. This list covers steps R1 to R5 of the alpha.14 build order, one section for each step. Before the steps, one section lists the field names and values that this list proposes. Each section of a step has three tables: the behaviors the step adds or changes, the older rows that the changed ones replace, and the older rows that the step removes. A table with no rows is left out. A row that is replaced or removed stands in its older list no longer. The tests of the builder run behind a feature of their own, and those of the axum sample behind one more.

Status of this list: a draft, not read yet.

## Field names and values this list proposes

The design leaves these to the step that builds them. Each is a proposal for the maintainer to accept. `graph-1` is defined in `alpha-14-structure.md`. The additions `unread`, `facts.resource`, `facts.package` and the hole `{}` are proposed in `graph-builder-dotnet.md`, and the Rust builder writes them the same way.

| Field or value (all proposed) | Holds |
| --- | --- |
| `builder` | `name` is `azimuth-graph-rust`, `version` is the version of the CLI's release, and `rust_analyzer` is the version of rust-analyzer |
| `facts.package` | `columns` `project` (the name of the Cargo package) and `package` (the name of the declared dependency), `file` its `Cargo.toml` |
| `interface_type` | the path of the trait with its crate, such as `api::Endpoint` |
| the cache | under `--cache`, `document.json` (the last `graph-1` document) and `inputs.json` (each input file with its digest, and the builder's version). A cache that cannot be read takes a full pass |
| the lines on standard error | `full pass: <reason>`, or `stored document` |
| the range message | `` rust-analyzer <version> is outside the range this builder was tested with, <low> to <high> `` |
| the missing component message | names `rust-analyzer`, the line `components = ["rust-analyzer", "rust-src"]` of `rust-toolchain.toml` and `rustup component add rust-analyzer rust-src` |

**The options.** `--root`, `--profile` (repeated), `--project-file`, `--cache` and `--version`, which prints the version and nothing else.

**A value of `routes` other than `axum`** is a reading error.

## Step R1. The Rust graph builder, cold pass

| Behavior | Quote from the design |
| --- | --- |
| `azimuth structure units` over the Rust sample starts `azimuth-graph-rust` and lists the units that the path kinds claim, with their roles | It reads the code through `rust-analyzer scip` of the repository's own toolchain. |
| The Rust builder fills `{type}` in a unit name with the crate, the module path and the item, such as `api::payouts::Approval` | in Rust `{type}` is the crate, the module path and the item, such as `api::payouts::Approval` |
| It fills `{module}` with the module path, such as `api::payouts::approve_payout::tests` | `{module}` is the module path, such as `api::payouts::approve_payout::tests` |
| With `implements` it matches the types that an `impl` of one of the named traits names | Rust: the types that an `impl` of one of these traits names, such as `"api::Endpoint"` |
| With `fn_attribute` it matches the modules that hold a function with one of the attributes | Rust: by code, the modules that hold a function with one of these attributes, such as `"test"` or `"tokio::test"` |
| An attribute also matches by the macro that it resolves to | an attribute matches as written or by the macro it resolves to |
| With `cfg_test` it matches the modules that `#[cfg(test)]` gates | Rust: `true` for the modules that `#[cfg(test)]` gates |
| Tests in `tests.rs` in the folder of a module are a unit of their own, apart from the module's unit | In Rust, write `#[cfg(test)] mod tests;` and put the tests in `tests.rs` in the folder of the module. |
| An inline test module that a test kind matches is a unit in the same file as the operation unit | Where a test kind matches the module, the file holds an operation and a test, and structure lint reports the file. |
| The Rust builder names under `unclaimed` a source file of the workspace that no kind claims | **The graph builder names the files that no kind claims, among the files it reads.** |
| `azimuth structure facts` shows a reference from the Rust slice to the policy with the member that it calls | references between units, with the member used |
| The references from a test module of the Rust sample name the units and members that its tests call | what each test calls |
| A call through `dyn Trait` or a generic bound is reported as a reference to the trait's unit with the member | For reach, a call through an interface counts as a reference to each implementation of the called member. |
| An `impl Trait for Type` is listed under `implementations` with the trait and the members that it implements | the implementations of interfaces, with their members |
| An `impl` that implements a trait with no member of its own is not listed | An implementation with no such member is not listed. |
| With `reached_with = "T"` a unit that implements `Handler<T>` holds the unit of `T` under `reached_with` | .NET and Rust: `"T"`, the type argument of the implemented interface or trait, whose unit reaches this one |
| Every slice that submits a `&dyn Endpoint` is listed as an implementation of `api::Endpoint` | every slice of a Rust service submits a `&dyn Endpoint`, and `app` calls `Endpoint::register` on each |
| The references from the unit of `main.rs` of each binary target are reported from it | where start-up begins |
| Each declared dependency of each Cargo package of the workspace is a row of `package` | in Rust the project is a Cargo package, and each of its declared dependencies is a package |
| A declared fact with a `call` selection gives a row for each call that the Rust code makes | The structure profile declares which calls a graph builder records as facts, in a `[[fact]]` table with a call selection and columns. |
| The receiver of an associated function is its type, so `TcpStream::connect(addr)` has the receiver `std::net::TcpStream` | `TcpStream::connect(addr)` has the receiver `std::net::TcpStream` |
| The receiver of a free function is its module, so `std::env::var` has the receiver `std::env` | `std::env::var("PAYOUTS_LIMIT")` has the receiver `std::env` |
| A `creation` selection picks out struct expressions | A selection `creation` picks out struct expressions. |
| A `format!` argument has the form `interpolated` | **In Rust, a `format!` call is an interpolated text.** |
| A file that `include_str!`, `include_bytes!` or `include!` names is among the `files` of the unit where the macro stands | **The Rust graph builder adds a file that `include_str!`, `include_bytes!` or `include!` names to the files of the unit where the macro stands.** |
| A file that calls a macro whose arguments rust-analyzer did not resolve is listed under `unreadable` | **The Rust graph builder reports a file as unreadable where a macro in it was not expanded.** |
| `azimuth-graph-rust` reports its own version and the version of rust-analyzer in its document | The builder reports its own version and the version of rust-analyzer |
| A `[builder]` key that neither the core nor the Rust builder reads stops the command as a reading error, with status 2 | **An unknown key is a reading error.** |
| A profile of the Rust builder without `workspace` under `[builder]` is a reading error | required by the Rust graph builder |

## Step R2. Offers, registering references and needs in the Rust builder

| Behavior | Quote from the design |
| --- | --- |
| With `routes = "axum"`, `.route` with `get`, `post`, `put`, `patch`, `delete` or `on` gives one offer for each handler, at the handler's unit | `.route` with `get`, `post`, `put`, `patch`, `delete` or `on` gives one offer for each handler. |
| `.route("/api/payouts", get(list).post(create))` gives `GET /api/payouts` at `list` and `POST /api/payouts` at `create` | gives the offers `GET /api/payouts` at `list` and `POST /api/payouts` at `create` |
| With no `routes` key the Rust builder reports no offers | default: the builder reads no offers |
| `.nest` gives the offers of a function of the workspace under its prefix | `.nest` adds the routes of a function of the workspace under a prefix |
| `.merge` gives the offers of the other router with no prefix | and `.merge` adds them with no prefix |
| `route_service`, `fallback` and `nest_service` give no offer | `route_service`, `fallback` and `nest_service` give no offer |
| The reference to each handler that `.route` names carries `registers` | The unit of the handler offers it, and the reference to the handler is a registering reference. |
| The reference to a router that `.nest` or `.merge` adds carries `registers` | global code does not reach the router through the call |
| A chain `Request::builder().method("POST").uri(…)` under an entry with `verb_call = "method"` gives a need with POST | `"method"` for `Request::builder().method("POST").uri(…)` |
| A call `client.request(Method::POST, url)` under an entry with `verb_argument = 0` gives a need with POST | such as `0` for `client.request(Method::POST, url)` |
| `format!("{base}/api/payouts/{id}")` under an entry with `base = "base"` gives the need `api: GET /api/payouts/{id}` | `format!("{base}/api/payouts/{id}")` in a test of `api` gives the need `api: GET /api/payouts/{id}` when an entry names `base = "base"` |
| Each `{…}` placeholder of a `format!` address is a hole, and one at the start is the base | Each `{…}` placeholder is a hole, and a placeholder at the start is the base. |
| Where two entries match one Rust call, the first declared one decides | **The first entry that matches a call decides.** |
| A Rust call that no entry matches gives no need | A call that no entry matches is unread |
| A Rust helper whose path parameter goes straight into the call gives the need of the path that its caller passes | **The builder reads a helper whose path parameter goes straight into the call.** |
| A Rust call inside a loop gives no need | **A call inside a loop is unread.** |
| A landing call of the Rust sample with `address = "path"`, `"glob"` or `"regex"` gives the need that its form states | **A landing call is a `[[need]]` entry like any other.** |

## Step R3. Resource finders in the Rust builder

| Behavior | Quote from the design |
| --- | --- |
| `std::env::var("PAYOUTS_LIMIT")` under a `[[resource]]` entry with the receiver `std::env` is a `setting` that its unit uses | and `std::env::var("PAYOUTS_LIMIT")` has the receiver `std::env` |
| A `[[resource]]` entry with `files` and `keys` over the Rust sample gives a row for each key | Or it picks out files with `files` and reads their keys with `keys`. |
| A setting name that the code builds at run time gives no row | A name that the builder cannot read is unread, as for a route. |

## Step R4. The cache of the Rust builder

| Behavior | Quote from the design |
| --- | --- |
| After a pass the Rust builder has stored its document in `.azimuth/graph/<area>/` | **The Rust graph builder keeps the document of its last pass on disk** |
| A second run with no edit returns the stored document and starts no rust-analyzer | an agent runs `azimuth status` twice with no edit, and the second run starts no rust-analyzer |
| After an edit of a source file it takes a full pass | Any change takes a full pass, because rust-analyzer keeps nothing between runs. |
| After an edit of a `Cargo.toml`, of `Cargo.lock` or of `rust-toolchain.toml` it takes a full pass | under the digests of the files it read, the `Cargo.toml` and `Cargo.lock` files and `rust-toolchain.toml` |
| The stored document equals the document of a cold pass over the same tree | While none changed, it returns that document. |

## Step R5. The Rust builder in the release

| Behavior | Quote from the design |
| --- | --- |
| A release holds `azimuth-graph-rust` for each target of the CLI | The Rust builder is the binary `azimuth-graph-rust`, which comes with the CLI |
| The install script puts the builder in the folder of the CLI's version, beside the CLI | which comes with the CLI, as `azimuth-cargo` does |
| The core finds the builder first in its own version's folder, before a copy on the `PATH` | the core finds it first in its own version's folder |
| Without rust-analyzer the message names the missing program and how to install it | A missing builder is a named state: the command says which program is missing and how to install it. |
| With a rust-analyzer outside the tested range the builder refuses it, naming the version and the range | it refuses a rust-analyzer outside the range it was tested with, naming the version and the range |
| For a missing `azimuth-graph-rust` the message of a `structure` command holds the CLI's install line | The CLI knows the install lines of its own builders |
| The install script verifies every download before it moves the link, also that of the Rust builder | comes with the CLI, as `azimuth-cargo` does |
| When any of the downloads fails, also that of the Rust builder, the install changes nothing | When either fails, the install changes nothing |
| When a binary of the CLI, of the adapter or of the Rust builder is missing for a target, the release script stops, names the file, and publishes nothing | which comes with the CLI, as `azimuth-cargo` does |

| Replaces | In |
| --- | --- |
| The install script verifies both downloads before it moves the link | `cargo-test-adapter.md` |
| When either download fails, the install changes nothing | `cargo-test-adapter.md` |
| When a binary of the CLI or of the adapter is missing for a target, the release script stops, names the file, and publishes nothing | `cargo-test-adapter.md` |
