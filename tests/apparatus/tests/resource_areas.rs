//! Step 47 of docs/increments/alpha-14-intent-and-views.md: the `resources` entry of an `[[area]]`,
//! and the columns `area` and `edge_area` of the built-in fact `resource`. The builder is
//! `test-graph-builder`, which prints the document a test wrote.

use azimuth_tests::*;
use serde_json::Value;

const TABLES_IN_PAYOUTS_DB: &str = "resources = { table = \"payouts-db\" }\n";
const TABLES_IN_LEDGER_DB: &str = "resources = { table = \"ledger-db\" }\n";

const CONFIGURATION: &str = "configuration/Payout";

/// What the `[[area]]` of `api` and of `worker` hold in the project file besides name and
/// repository, and the structure profile of each. `payouts-db` and `ledger-db` have none.
struct Payouts {
    api_entry: &'static str,
    worker_entry: &'static str,
    api_profile: String,
    worker_profile: String,
}

impl Payouts {
    fn new() -> Payouts {
        Payouts {
            api_entry: "",
            worker_entry: "",
            api_profile: "azimuth/structure/api.toml".to_string(),
            worker_profile: "azimuth/structure/worker.toml".to_string(),
        }
    }

    fn repo(&self, api: &Value, worker: &Value) -> Repo {
        let repo = Repo::in_new_folder("payouts", "main");
        let mut project = format!(
            "cli = \"{}\"\n\n[[repository]]\nname = \"payouts\"\ntarget = \"main\"\n",
            cli_version()
        );
        let mut repository = "model_repository = \"payouts\"\nname = \"payouts\"\n".to_string();
        for (area, entry, profile, document) in [
            ("api", self.api_entry, &self.api_profile, api),
            ("worker", self.worker_entry, &self.worker_profile, worker),
        ] {
            project.push_str(&format!("\n[[area]]\nname = \"{area}\"\nrepository = \"payouts\"\n{entry}\n[[component]]\nname = \"{area}\"\nareas = [\"{area}\"]\n"));
            repository.push_str(&format!(
                "\n[[area]]\nname = \"{area}\"\nmounts = [\"{area}\"]\nprofile = \"{profile}\"\n"
            ));
            let graph = repo.beside(&format!("{area}.json"));
            repo.write(
                profile,
                &format!(
                    "{}\n{GRAPH_KINDS}",
                    graph_builder_table(&format!("--document {}", graph.display()))
                ),
            );
            repo.write(&format!("{area}/readme.txt"), "the code of the area\n");
            repo.write_graph(&format!("{area}.json"), document);
        }
        for area in ["payouts-db", "ledger-db"] {
            project.push_str(&format!(
                "\n[[area]]\nname = \"{area}\"\nrepository = \"payouts\"\n"
            ));
            repository.push_str(&format!("\n[[area]]\nname = \"{area}\"\nmounts = []\n"));
        }
        repo.write(PROJECT_FILE, &project);
        repo.write(REPOSITORY_FILE, &repository);
        repo.commit_all("the payouts project");
        repo
    }
}

fn edge(kind: &str, name: &str, edge: &str, unit: &str) -> Value {
    json!({ "unit": unit, "file": "Code.txt", "line": 1,
        "columns": { "kind": kind, "name": name, "edge": edge } })
}

fn document(rows: &[Value]) -> Value {
    graph_document(json!({ "facts": { "resource": rows } }))
}

fn no_edges() -> Value {
    document(&[])
}

fn payouts_table() -> Value {
    edge("table", "payouts", "defines", CONFIGURATION)
}

/// `api` maps its tables to `payouts-db` and finds these edges; `worker` finds none.
fn api_with_mapped_tables(rows: &[Value]) -> Repo {
    Payouts {
        api_entry: TABLES_IN_PAYOUTS_DB,
        ..Payouts::new()
    }
    .repo(&document(rows), &no_edges())
}

fn printed_rows(repo: &Repo) -> Vec<Value> {
    let output = repo.azimuth(&["structure", "facts", "--json"]);
    output.expect_status(0);
    let document = output.json();
    document["facts"]["resource"]
        .as_array()
        .unwrap_or_else(|| panic!("no fact `resource`: {document:#}"))
        .clone()
}

/// The columns `area` and `edge_area` of each row of the name, in the order of `edge_area`.
fn areas_of<'a>(rows: &'a [Value], name: &str) -> Vec<(&'a str, &'a str)> {
    let mut areas: Vec<(&str, &str)> = rows
        .iter()
        .filter(|row| row["columns"]["name"] == name)
        .map(|row| {
            let column = |key: &str| row["columns"][key].as_str().unwrap_or("(no column)");
            (column("area"), column("edge_area"))
        })
        .collect();
    areas.sort_by_key(|(_, edge_area)| *edge_area);
    areas
}

// behavior-alpha-14-intent-and-views: With `resources = { table = "payouts-db" }` on the `[[area]]` of `api`, the row of a table that the profile of `api` finds has `area` `payouts-db`
#[test]
fn a_table_of_a_mapped_kind_lives_in_the_mapped_area() {
    let rows = printed_rows(&api_with_mapped_tables(&[payouts_table()]));

    let areas: Vec<&Value> = rows.iter().map(|row| &row["columns"]["area"]).collect();
    assert_eq!(areas, [&json!("payouts-db")], "{rows:#?}");
}

// behavior-alpha-14-intent-and-views: The same row has `edge_area` `api` and the unit where the builder found the edge
#[test]
fn a_mapped_row_keeps_the_area_and_the_unit_of_the_edge() {
    let rows = printed_rows(&api_with_mapped_tables(&[payouts_table()]));

    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0]["columns"]["edge_area"], "api", "{rows:#?}");
    assert_eq!(rows[0]["columns"]["unit"], CONFIGURATION, "{rows:#?}");
}

// behavior-alpha-14-intent-and-views: A setting of `api`, a kind with no entry, keeps `area` `api` and `edge_area` `api`
#[test]
fn a_setting_beside_mapped_tables_stays_in_the_area_of_its_edge() {
    let setting = edge("setting", "Payouts:Limits", "uses", "Payouts/ApprovePayout");

    let rows = printed_rows(&api_with_mapped_tables(&[payouts_table(), setting]));

    assert_eq!(
        areas_of(&rows, "Payouts:Limits"),
        [("api", "api")],
        "{rows:#?}"
    );
}

// behavior-alpha-14-intent-and-views: A table that `api` and `worker` both map to `payouts-db` gives rows with the same `area` and different `edge_area`
#[test]
fn a_table_of_two_areas_is_one_resource_with_two_edge_areas() {
    let repo = Payouts {
        api_entry: TABLES_IN_PAYOUTS_DB,
        worker_entry: TABLES_IN_PAYOUTS_DB,
        ..Payouts::new()
    }
    .repo(
        &document(&[payouts_table()]),
        &document(&[edge("table", "payouts", "uses", "Payouts/SendPayout")]),
    );

    let rows = printed_rows(&repo);

    assert_eq!(
        areas_of(&rows, "payouts"),
        [("payouts-db", "api"), ("payouts-db", "worker")],
        "{rows:#?}"
    );
}

// behavior-alpha-14-intent-and-views: A rule over the fact `resource` may select rows by `edge_area` in `where`
#[test]
fn a_rule_selects_rows_by_the_area_of_the_edge() {
    let repo = api_with_mapped_tables(&[payouts_table()]);
    for (id, edge_area) in [("edges-of-api", "api"), ("edges-of-payouts-db", "payouts-db")] {
        repo.append(
            "azimuth/structure/api.toml",
            &format!("\n[[rule]]\nid = \"{id}\"\nsays = \"A table has no edge here.\"\nlevel = \"warn\"\nforbidden = {{ fact = \"resource\", where = [{{ edge_area = \"{edge_area}\" }}] }}\n"),
        );
    }

    let output = repo.azimuth(&["structure", "lint", "--json"]);

    let printed = output.json();
    let found: Vec<&Value> = printed["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("no findings: {}", output.text()))
        .iter()
        .map(|finding| &finding["rule"])
        .filter(|rule| rule.as_str().is_some_and(|id| id.starts_with("edges-of-")))
        .collect();
    assert_eq!(found, [&json!("edges-of-api")], "{}", output.text());
}

/// The entry is added to the `[[area]]` of `api`. Every command that reads the project must refuse
/// it and name the area of the entry, which an unknown key would not do.
fn expect_every_command_to_refuse(entry: &'static str, area: &str) {
    let repo = Payouts {
        api_entry: entry,
        ..Payouts::new()
    }
    .repo(&no_edges(), &no_edges());

    for command in [
        &["status"][..],
        &["lint"],
        &["run"],
        &["change", "diff"],
        &["structure", "guide", "api"],
        &["structure", "units"],
        &["structure", "facts"],
        &["structure", "lint"],
    ] {
        let output = repo.azimuth(command);
        output.expect_status(2);
        assert!(
            output.text().contains(area),
            "`{}` does not name `{area}`:\n{}",
            command.join(" "),
            output.text()
        );
    }
}

// behavior-alpha-14-intent-and-views: A `resources` entry that names an undeclared area is a reading error, and every command ends with status 2
#[test]
fn an_entry_that_names_an_undeclared_area_stops_every_command() {
    expect_every_command_to_refuse(
        "resources = { table = \"payouts-archive\" }\n",
        "payouts-archive",
    );
}

// behavior-alpha-14-intent-and-views: A `resources` entry that names an area with a structure profile is a reading error
#[test]
fn an_entry_that_names_an_area_with_a_profile_is_a_reading_error() {
    let repo = Payouts {
        api_entry: "resources = { table = \"worker\" }\n",
        ..Payouts::new()
    }
    .repo(&no_edges(), &no_edges());

    let messages = repo.reading_error_messages();

    assert!(
        messages.contains("resources") && messages.contains("`worker`"),
        "{messages}"
    );
}

// behavior-alpha-14-intent-and-views: `azimuth status` and `azimuth lint` end with status 2 when a `resources` entry names an area that has a profile in the `repository.toml` of another checkout
#[test]
fn status_and_lint_refuse_an_entry_that_names_a_profiled_area_of_another_checkout() {
    // The area `api` stands in `payouts`, the model repository, and `cli` in `payouts-cli`.
    let workspace = Workspace::new();
    workspace.model.replace(
        PROJECT_FILE,
        "[[area]]\nname = \"api\"\n",
        "[[area]]\nname = \"api\"\nresources = { table = \"cli\" }\n",
    );
    workspace.model.write(
        CHECKOUTS_FILE,
        &format!("{CODE_REPOSITORY} = \"../{CODE_REPOSITORY}\"\n"),
    );
    workspace.model.commit_all("the tables of the api live in cli");
    workspace.cli.append(
        REPOSITORY_FILE,
        "profile = \"azimuth/structure/cli.toml\"\n",
    );
    let graph = workspace.cli.beside("cli.json");
    workspace.cli.write(
        "azimuth/structure/cli.toml",
        &format!(
            "{}\n{GRAPH_KINDS}",
            graph_builder_table(&format!("--document {}", graph.display()))
        ),
    );
    workspace.cli.write_graph("cli.json", &no_edges());
    workspace.cli.commit_all("a structure profile for cli");

    let lint_of_all = workspace.model.azimuth(&["lint", "--all"]);
    let status = workspace.model.azimuth(&["status"]);
    // The profile stands in `payouts-cli`, and this lint runs in `payouts`.
    let lint = workspace.model.azimuth(&["lint"]);

    for output in [lint_of_all, status, lint] {
        output.expect_status(2);
        let text = output.text();
        assert!(
            text.contains("`resources` of the area `api`") && text.contains("`cli`"),
            "{text}"
        );
    }
}

// behavior-alpha-14-intent-and-views: The core applies the mapping to `resource` rows of a `graph-1` whose builder reports every edge in the area it reads
#[test]
fn the_core_maps_the_edges_that_a_builder_reports_in_its_own_area() {
    let mut edges = [
        payouts_table(),
        edge("table", "payouts", "uses", "Payouts/ApprovePayout"),
    ];
    for row in &mut edges {
        row["columns"]["area"] = json!("api");
    }
    let repo = api_with_mapped_tables(&edges);

    let output = repo.azimuth(&["structure", "facts"]);

    output.expect_status(0);
    let lines: Vec<&str> = output
        .stdout
        .lines()
        .filter(|line| line.contains("name = payouts,"))
        .collect();
    assert_eq!(lines.len(), 2, "{}", output.text());
    for line in lines {
        assert!(
            line.split(", ").any(|part| part == "area = payouts-db")
                && line.split(", ").any(|part| part == "edge_area = api"),
            "{line:?}"
        );
    }
}

// behavior-alpha-14-intent-and-views: A `resources` entry stands on the `[[area]]` of the project file, and the same structure profile reads two areas with different entries
#[test]
fn one_profile_reads_two_areas_that_map_to_different_areas() {
    let profile = "azimuth/structure/service.toml".to_string();
    let shared = Payouts {
        api_entry: TABLES_IN_PAYOUTS_DB,
        worker_entry: TABLES_IN_LEDGER_DB,
        api_profile: profile.clone(),
        worker_profile: profile,
    };
    // One profile file holds one builder command, so both areas report the same document.
    let table = document(&[payouts_table()]);

    let rows = printed_rows(&shared.repo(&table, &table));

    assert_eq!(
        areas_of(&rows, "payouts"),
        [("payouts-db", "api"), ("ledger-db", "worker")],
        "{rows:#?}"
    );
}
