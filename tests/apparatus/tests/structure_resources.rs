//! The core side of step 25 of docs/increments/graph-builder-dotnet.md: the columns of the built-in
//! fact `resource`, what `azimuth structure facts` prints under it, and rules over it. The builder
//! is `test-graph-builder`, which prints the document a test wrote.

use azimuth_tests::*;

const RULE_ID: &str = "slices-read-no-setting";

fn resource_rows() -> serde_json::Value {
    json!({
        "resource": [
            { "unit": "Loans/Lend", "file": "desk/Lend.txt", "line": 4,
              "columns": { "kind": "setting", "name": "Loans:Limit", "edge": "uses" } },
            { "file": "desk/appsettings.json", "line": 2,
              "columns": { "kind": "setting", "name": "Loans:Days", "edge": "defines" } }
        ]
    })
}

fn document() -> serde_json::Value {
    graph_document(json!({ "facts": resource_rows() }))
}

fn printed_rows(repo: &Repo) -> Vec<serde_json::Value> {
    let output = repo.azimuth(&["structure", "facts", "--json"]);
    output.expect_status(0);
    let document = output.json();
    document["facts"]["resource"]
        .as_array()
        .unwrap_or_else(|| panic!("no fact `resource`: {document:#}"))
        .clone()
}

fn named<'a>(rows: &'a [serde_json::Value], name: &str) -> &'a serde_json::Value {
    rows.iter()
        .find(|row| row["columns"]["name"] == name)
        .unwrap_or_else(|| panic!("no row of `{name}`: {rows:#?}"))
}

// behavior-graph-builder-dotnet: `azimuth structure facts` prints each edge under `resource`, with `kind`, `name`, `area`, `edge_area`, `unit` and `edge`
#[test]
fn facts_json_holds_the_columns_of_each_edge() {
    let rows = printed_rows(&Repo::desk_with_graph(&document()));

    assert_eq!(rows.len(), 2, "{rows:#?}");
    assert_eq!(
        named(&rows, "Loans:Limit")["columns"],
        json!({ "kind": "setting", "name": "Loans:Limit", "area": "all", "edge_area": "all", "unit": "Loans/Lend", "edge": "uses" })
    );
    assert_eq!(
        named(&rows, "Loans:Days")["columns"],
        json!({ "kind": "setting", "name": "Loans:Days", "area": "all", "edge_area": "all", "edge": "defines" })
    );
}

// behavior-graph-builder-dotnet: `azimuth structure facts` prints each edge under `resource`, with `kind`, `name`, `area`, `edge_area`, `unit` and `edge`
#[test]
fn facts_text_prints_each_edge() {
    let repo = Repo::desk_with_graph(&document());

    let output = repo.azimuth(&["structure", "facts"]);

    output.expect_status(0);
    let line = output
        .stdout
        .lines()
        .find(|line| line.contains("Loans:Limit"))
        .unwrap_or_else(|| panic!("no line of the edge:\n{}", output.text()));
    for word in ["kind = setting", "area = all", "edge_area = all", "Loans/Lend", "edge = uses"] {
        assert!(line.contains(word), "no {word:?} in {line:?}");
    }
}

// behavior-graph-builder-dotnet: With no `resources` entry for its kind on the area, the `area` of a row is the area that the structure profile reads
#[test]
fn each_row_has_the_area_of_the_profile_that_read_it() {
    let row = |name: &str| {
        graph_document(json!({ "facts": { "resource": [
            { "file": "code.txt", "line": 1, "columns": { "kind": "setting", "name": name, "edge": "uses" } }
        ] } }))
    };
    let repo = Repo::two_areas_with_graphs(&row("Api:Limit"), &row("Website:Limit"));

    let rows = printed_rows(&repo);

    assert_eq!(
        named(&rows, "Api:Limit")["columns"]["area"],
        "api",
        "{rows:#?}"
    );
    assert_eq!(
        named(&rows, "Website:Limit")["columns"]["area"],
        "website",
        "{rows:#?}"
    );
}

// behavior-graph-builder-dotnet: A rule over the fact `resource` judges the rows that the builder reports
#[test]
fn a_rule_over_resource_reports_the_rows_that_it_picks() {
    let profile = format!(
        "{}\n{GRAPH_KINDS}\n[[rule]]\nid = \"{RULE_ID}\"\nsays = \"A slice reads no setting.\"\nlevel = \"warn\"\nforbidden = {{ fact = \"resource\", where = [{{ area = \"all\", unit = \"Loans/Lend\", kind = \"setting\", edge = \"uses\" }}] }}\n",
        graph_builder_table("--document ../graph.json")
    );
    let repo = Repo::desk_with_profile(&profile, &[]);
    repo.write_graph("graph.json", &document());

    let output = repo.azimuth(&["structure", "lint", "--json"]);

    let printed = output.json();
    let found: Vec<(&serde_json::Value, &serde_json::Value)> = printed["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("no findings: {printed:#}"))
        .iter()
        .filter(|finding| finding["rule"] == RULE_ID)
        .map(|finding| (&finding["file"], &finding["line"]))
        .collect();
    assert_eq!(
        found,
        [(&json!("desk/Lend.txt"), &json!(4))],
        "{}",
        output.text()
    );
}
