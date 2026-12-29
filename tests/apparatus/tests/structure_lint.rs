//! The behaviors of step 16 of docs/increments/alpha-14-structure.md on what `azimuth structure
//! lint` judges: the core rule on references to operations, the `reference` and `fact` rules of a
//! structure profile, the built-in facts and the planted cases. The builder is `test-graph-builder`,
//! which prints the document a test wrote, and adds the facts of a planted case while its file is
//! in the tree.
//!
//! A finding is read from the text output, as one line with its place and its message. Most
//! profiles here manage the whole area, so that a finding ends the command with status 1. A rule
//! with no planted case is a finding of its own, so a test of a verdict asks which lines name the
//! places in the code.

use std::process::Stdio;
use std::time::{Duration, Instant};

use azimuth_tests::*;

const LINT: [&str; 2] = ["structure", "lint"];

const MANAGED: &str = "managed = [\".\"]\n";

const CORE_SAYS: &str = "Only tests, apparatus and global units reference an operation.";
const CORE_GUIDE: &str = "Do not call another operation. Move what both need into shared code.";

/// Each kind with its folder and its role.
const KINDS: [(&str, &str, &str); 9] = [
    ("slice", "desk", "operation"),
    ("setup", "setup", "setup"),
    ("shared", "shared", "shared"),
    ("entity", "entity", "shared"),
    ("policy", "policy", "private"),
    ("start-up", "root", "global"),
    ("loose", "other", "other"),
    ("test", "tests", "test"),
    ("harness", "harness", "apparatus"),
];

const HTTP_FACT: &str = "\n[[fact]]\nname = \"low_level_http\"\nselect = [{ creation = { type = [\"System.Net.Sockets.Socket\"] } }]\ncolumns = { api = \"callee\", form = \"argument_form:0\", target = { declared_at = \"api\" } }\n";

// The graph

fn kind_of(spec: &str) -> (&'static str, &'static str, &'static str, &str) {
    let (kind, name) = spec.split_once(':').unwrap_or_else(|| panic!("`{spec}` is not kind:Name"));
    let (kind, folder, role) = KINDS.iter().find(|known| known.0 == kind).unwrap_or_else(|| panic!("no kind {kind}"));
    (kind, folder, role, name)
}

/// The file of a unit, given as `kind:Name`.
fn file_of(spec: &str) -> String {
    let (_, folder, _, name) = kind_of(spec);
    format!("{folder}/{name}.txt")
}

fn unit_in(spec: &str, file: &str) -> serde_json::Value {
    let (kind, _, role, name) = kind_of(spec);
    json!({ "name": name, "kind": kind, "role": role, "files": [{ "file": file, "first_line": 1, "last_line": 9 }] })
}

fn unit(spec: &str) -> serde_json::Value {
    unit_in(spec, &file_of(spec))
}

fn name_of(spec: &str) -> &str {
    kind_of(spec).3
}

fn reference(from: &str, to: &str) -> serde_json::Value {
    json!({ "from": name_of(from), "to": name_of(to), "member": "Run", "file": file_of(from), "line": 3 })
}

/// The document with these units, a test that reaches every one of them, and the further lists.
fn graph(units: &[serde_json::Value], references: &[serde_json::Value], further: serde_json::Value) -> serde_json::Value {
    let mut all_units = units.to_vec();
    let mut all_references = references.to_vec();
    all_units.push(unit("test:Reach"));
    for reached in units {
        all_references.push(json!({ "from": "Reach", "to": reached["name"], "file": "tests/Reach.txt", "line": 2 }));
    }
    let mut lists = json!({ "units": all_units, "references": all_references });
    for (name, list) in further.as_object().expect("the further lists") {
        lists[name] = list.clone();
    }
    graph_document(lists)
}

fn units(specs: &[&str]) -> Vec<serde_json::Value> {
    specs.iter().map(|spec| unit(spec)).collect()
}

fn references(pairs: &[(&str, &str)]) -> Vec<serde_json::Value> {
    pairs.iter().map(|(from, to)| reference(from, to)).collect()
}

/// The document whose units are the ends of these references.
fn graph_of(pairs: &[(&str, &str)]) -> serde_json::Value {
    let mut specs: Vec<&str> = pairs.iter().flat_map(|(from, to)| [*from, *to]).collect();
    specs.sort_unstable();
    specs.dedup();
    graph(&units(&specs), &references(pairs), json!({}))
}

// The repository

fn kinds() -> String {
    KINDS
        .iter()
        .map(|(kind, folder, role)| {
            format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"{folder}/{{Name}}.txt\" }}\nunit_name = \"{{Name}}\"\n")
        })
        .collect()
}

fn says(id: &str) -> String {
    format!("The desk asks for {id}.")
}

fn rule(id: &str, lines: &str) -> String {
    format!("\n[[rule]]\nid = \"{id}\"\nsays = \"{}\"\n{lines}\n", says(id))
}

fn forbidden_reference(id: &str, from: &str, to: &str) -> String {
    rule(id, &format!("forbidden = {{ reference = {{ from = {from}, to = {to} }} }}"))
}

fn forbidden_rows(id: &str, conditions: &str) -> String {
    rule(id, &format!("forbidden = {{ fact = \"low_level_http\", where = [{conditions}] }}"))
}

/// The desk whose builder prints the document. `top` holds the keys of the top level of the profile,
/// `builder` further arguments of the builder, `tail` the rules and facts.
fn desk_with(top: &str, builder: &str, tail: &str, files: &[(&str, &str)], document: &serde_json::Value) -> Repo {
    let profile = format!(
        "{top}\n[builder]\ncommand = \"test-graph-builder --document ../graph.json{builder}\"\n{}{tail}",
        kinds()
    );
    let repo = Repo::desk_with_profile(&profile, files);
    repo.write_graph("graph.json", document);
    repo
}

fn desk(tail: &str, document: &serde_json::Value) -> Repo {
    desk_with(MANAGED, "", tail, &[], document)
}

// The findings

fn lint(repo: &Repo, status: i32) -> Output {
    let output = repo.azimuth(&LINT);
    output.expect_status(status);
    output
}

fn lines_about<'a>(output: &'a Output, file: &str, word: &str) -> Vec<&'a str> {
    let place = format!("{file}:");
    output.stdout.lines().filter(|line| line.contains(&place) && line.contains(word)).collect()
}

fn reported(output: &Output, file: &str, word: &str) {
    assert!(!lines_about(output, file, word).is_empty(), "no finding at {file} with {word:?}:\n{}", output.text());
}

fn not_reported(output: &Output, file: &str, word: &str) {
    assert!(lines_about(output, file, word).is_empty(), "a finding at {file} with {word:?}:\n{}", output.text());
}

/// The findings of the rule are exactly at the units of `at`, and at none of `not_at`.
fn rule_reports(output: &Output, id: &str, at: &[&str], not_at: &[&str]) {
    for spec in at {
        reported(output, &file_of(spec), &says(id));
    }
    for spec in not_at {
        not_reported(output, &file_of(spec), &says(id));
    }
}

/// The core rule reports the one reference from `from` to an operation, and ends the command.
fn expect_core_finding(from: &str) {
    let lend = "slice:Lend";
    let repo = desk("", &graph_of(&[(from, lend)]));
    let output = lint(&repo, 1);
    reported(&output, &file_of(from), CORE_SAYS);
    not_reported(&output, &file_of(lend), CORE_SAYS);
}

fn expect_no_core_finding(from: &str) {
    let repo = desk("", &graph_of(&[(from, "slice:Lend")]));
    let output = lint(&repo, 0);
    not_reported(&output, &file_of(from), CORE_SAYS);
}

// The core rule

// behavior-alpha-14-structure: `azimuth structure lint` reports a reference to a unit of the role operation from another operation
// behavior-alpha-14-structure: The core rule is evaluated for a structure profile that has no `[[rule]]`
#[test]
fn a_reference_from_another_operation_is_reported() {
    expect_core_finding("slice:Return");
}

// behavior-alpha-14-structure: It reports a reference to an operation from a unit of the role setup
#[test]
fn a_reference_from_a_setup_is_reported() {
    expect_core_finding("setup:LoansSetup");
}

// behavior-alpha-14-structure: It reports a reference to an operation from a shared unit
#[test]
fn a_reference_from_a_shared_unit_is_reported() {
    expect_core_finding("shared:Money");
}

// behavior-alpha-14-structure: It reports a reference to an operation from a private unit
#[test]
fn a_reference_from_a_private_unit_is_reported() {
    expect_core_finding("policy:LoanPolicy");
}

// behavior-alpha-14-structure: It reports a reference to an operation from a unit of the role other
#[test]
fn a_reference_from_a_unit_of_the_role_other_is_reported() {
    expect_core_finding("loose:Script");
}

// behavior-alpha-14-structure: A reference to an operation from a test gives no finding
#[test]
fn a_reference_from_a_test_is_no_finding() {
    expect_no_core_finding("test:LendTests");
}

// behavior-alpha-14-structure: A reference to an operation from apparatus gives no finding
#[test]
fn a_reference_from_apparatus_is_no_finding() {
    expect_no_core_finding("harness:SeedLoan");
}

// behavior-alpha-14-structure: A reference to an operation from a global unit gives no finding
#[test]
fn a_reference_from_a_global_unit_is_no_finding() {
    expect_no_core_finding("start-up:Program");
}

// behavior-alpha-14-structure: A registering reference to an operation gives no finding of the core rule
#[test]
fn a_registering_reference_is_no_finding_of_the_core_rule() {
    let specs = units(&["shared:Router", "shared:Jobs", "slice:Lend", "slice:Return"]);
    let mut registering = reference("shared:Router", "slice:Lend");
    registering["registers"] = json!(true);
    let repo = desk("", &graph(&specs, &[registering], json!({})));
    let output = lint(&repo, 0);
    not_reported(&output, "shared/Router.txt", CORE_SAYS);

    let mut registering = reference("shared:Router", "slice:Lend");
    registering["registers"] = json!(true);
    let called = reference("shared:Jobs", "slice:Return");
    repo.write_graph("graph.json", &graph(&specs, &[registering, called], json!({})));
    let output = lint(&repo, 1);
    reported(&output, "shared/Jobs.txt", CORE_SAYS);
    not_reported(&output, "shared/Router.txt", CORE_SAYS);
}

/// An operation implements the interface of a shared unit, and no unit references the operation.
fn implementation_of_a_shared_interface(references_of_the_code: &[serde_json::Value]) -> serde_json::Value {
    graph(
        &units(&["shared:Gateway", "shared:Jobs", "slice:Lend", "slice:Return"]),
        references_of_the_code,
        json!({ "implementations": [{ "unit": "Lend", "interface": "Gateway", "interface_type": "Desk.IGateway",
            "members": ["Send"], "file": "desk/Lend.txt", "line": 2 }] }),
    )
}

// behavior-alpha-14-structure: An operation that implements an interface of a shared unit gives no finding of the core rule
#[test]
fn an_implementation_is_no_reference_for_the_core_rule() {
    let used = reference("slice:Lend", "shared:Gateway");
    let repo = desk("", &implementation_of_a_shared_interface(std::slice::from_ref(&used)));
    let output = lint(&repo, 0);
    not_reported(&output, "shared/Gateway.txt", CORE_SAYS);
    not_reported(&output, "desk/Lend.txt", CORE_SAYS);

    let called = reference("shared:Jobs", "slice:Return");
    repo.write_graph("graph.json", &implementation_of_a_shared_interface(&[used, called]));
    let output = lint(&repo, 1);
    reported(&output, "shared/Jobs.txt", CORE_SAYS);
    not_reported(&output, "shared/Gateway.txt", CORE_SAYS);
}

// behavior-alpha-14-structure: A `reference` rule that forbids references from a shared unit to an operation gives no finding for an operation that implements a shared interface
#[test]
fn an_implementation_is_no_reference_for_a_reference_rule() {
    const ID: &str = "shared-code-uses-no-slice";
    let document = implementation_of_a_shared_interface(&[reference("shared:Jobs", "slice:Return")]);
    let repo = desk(&forbidden_reference(ID, "{ role = \"shared\" }", "{ role = \"operation\" }"), &document);
    let output = lint(&repo, 1);
    rule_reports(&output, ID, &["shared:Jobs"], &["shared:Gateway", "slice:Lend"]);
}

// behavior-alpha-14-structure: In a structure profile with no `[builder]` the core rule does not run
#[test]
fn the_core_rule_does_not_run_without_a_builder() {
    let repo = Repo::desk_with_profile(
        &format!("{MANAGED}{}", kinds()),
        &[("desk/Lend.txt", "lend\n"), ("desk/Return.txt", "return calls lend\n")],
    );
    let output = lint(&repo, 0);
    assert!(!output.stdout.contains(CORE_SAYS), "{}", output.text());
    assert!(repo.graph_builder_starts().is_empty());
}

// The `reference` rules

// behavior-alpha-14-structure: A `forbidden` rule reports every match
#[test]
fn a_forbidden_rule_reports_every_match() {
    const ID: &str = "policies-use-no-entity";
    let repo = desk(
        &forbidden_reference(ID, "{ kind = \"policy\" }", "{ kind = \"entity\" }"),
        &graph_of(&[("policy:LoanPolicy", "entity:Loan"), ("policy:FinePolicy", "entity:Loan"), ("policy:DatePolicy", "shared:Money")]),
    );
    let output = lint(&repo, 1);
    rule_reports(&output, ID, &["policy:LoanPolicy", "policy:FinePolicy"], &["policy:DatePolicy"]);
}

// behavior-alpha-14-structure: A `required` rule with `reference` reports each unit that matches `from` and references no unit that matches `to`
#[test]
fn a_required_reference_rule_reports_each_unit_without_one() {
    const ID: &str = "slices-use-an-entity";
    let document = graph(
        &units(&["slice:Lend", "slice:Return", "slice:Renew", "entity:Loan", "shared:Money"]),
        &references(&[("slice:Lend", "entity:Loan"), ("slice:Return", "shared:Money")]),
        json!({}),
    );
    let tail = rule(ID, "required = { reference = { from = { kind = \"slice\" }, to = { kind = \"entity\" } } }");
    let output = lint(&desk(&tail, &document), 1);
    rule_reports(&output, ID, &["slice:Return", "slice:Renew"], &["slice:Lend"]);
}

// behavior-alpha-14-structure: An `allowed` rule with `reference` reports a reference from a unit that matches `from` to a unit that `to` does not name
#[test]
fn an_allowed_reference_rule_reports_what_the_list_does_not_name() {
    const ID: &str = "slices-use-shared-code-and-policies";
    let tail = rule(ID, "allowed = { reference = { from = { kind = \"slice\" }, to = [{ role = \"shared\" }, { kind = \"policy\" }] } }");
    let document = graph_of(&[
        ("slice:Lend", "shared:Money"),
        ("slice:Renew", "policy:LoanPolicy"),
        ("slice:Return", "harness:Scene"),
        ("setup:LoansSetup", "harness:Scene"),
    ]);
    let output = lint(&desk(&tail, &document), 1);
    rule_reports(&output, ID, &["slice:Return"], &["slice:Lend", "slice:Renew", "setup:LoansSetup"]);
}

// behavior-alpha-14-structure: A reference that breaks one of two rules that speak about it is reported, also when the other allows it
#[test]
fn two_rules_combine_by_and() {
    const ALLOWS: &str = "slices-use-shared-code";
    const FORBIDS: &str = "slices-use-no-clock";
    let tail = format!(
        "{}{}",
        rule(ALLOWS, "allowed = { reference = { from = { kind = \"slice\" }, to = { role = \"shared\" } } }"),
        forbidden_reference(FORBIDS, "{ kind = \"slice\" }", "{ path = \"shared/Clock.txt\" }"),
    );
    let document = graph_of(&[("slice:Lend", "shared:Clock"), ("slice:Return", "shared:Money")]);
    let output = lint(&desk(&tail, &document), 1);
    rule_reports(&output, FORBIDS, &["slice:Lend"], &["slice:Return"]);
    rule_reports(&output, ALLOWS, &[], &["slice:Lend", "slice:Return"]);
}

// behavior-alpha-14-structure: A reference to code outside the repository breaks no `reference` rule
#[test]
fn a_reference_to_code_outside_the_repository_breaks_no_rule() {
    const ID: &str = "slices-use-shared-code";
    let mut outside = reference("slice:Lend", "shared:Money");
    outside["to"] = json!("System.String");
    let document = graph(
        &units(&["slice:Lend", "slice:Return", "harness:Scene"]),
        &[outside, reference("slice:Return", "harness:Scene")],
        json!({}),
    );
    let tail = rule(ID, "allowed = { reference = { from = { kind = \"slice\" }, to = { role = \"shared\" } } }");
    let output = lint(&desk(&tail, &document), 1);
    rule_reports(&output, ID, &["slice:Return"], &["slice:Lend"]);
    not_reported(&output, "desk/Lend.txt", CORE_SAYS);
}

// behavior-alpha-14-structure: A rule whose `applies_to` names a role still judges a subject of another role that its verdict names
#[test]
fn applies_to_does_not_narrow_the_verdict() {
    const ID: &str = "helpers-use-no-entity";
    let tail = rule(
        ID,
        "applies_to = { role = \"test\" }\nforbidden = { reference = { from = { role = \"apparatus\" }, to = { kind = \"entity\" } } }",
    );
    let output = lint(&desk(&tail, &graph_of(&[("harness:SeedLoan", "entity:Loan")])), 1);
    rule_reports(&output, ID, &["harness:SeedLoan"], &[]);
}

// behavior-alpha-14-structure: The `message` of a finding of a rule holds its `says`
// behavior-alpha-14-structure: The `message` of a finding of a rule with an `author_guide` holds it
#[test]
fn a_finding_of_a_rule_holds_its_texts() {
    const ID: &str = "policies-use-no-entity";
    const GUIDE: &str = "Pass the value of the loan to the policy.";
    let tail = rule(
        ID,
        &format!("author_guide = \"{GUIDE}\"\nforbidden = {{ reference = {{ from = {{ kind = \"policy\" }}, to = {{ kind = \"entity\" }} }} }}"),
    );
    let output = lint(&desk(&tail, &graph_of(&[("policy:LoanPolicy", "entity:Loan")])), 1);
    reported(&output, "policy/LoanPolicy.txt", &says(ID));
    let lines = lines_about(&output, "policy/LoanPolicy.txt", &says(ID));
    assert!(lines.iter().all(|line| line.contains(GUIDE)), "{}", output.text());
}

// behavior-alpha-14-structure: The `message` of a finding of the core rule holds the `says` and the `author_guide` that the core holds
#[test]
fn a_finding_of_the_core_rule_holds_its_texts() {
    let output = lint(&desk("", &graph_of(&[("slice:Return", "slice:Lend")])), 1);
    let lines = lines_about(&output, "desk/Return.txt", CORE_SAYS);
    assert!(!lines.is_empty() && lines.iter().all(|line| line.contains(CORE_GUIDE)), "{}", output.text());
}

// Concern files and builders

// behavior-alpha-14-structure: A rule of a concern file is judged as a rule of the structure profile is
#[test]
fn a_rule_of_a_concern_file_is_judged() {
    const ID: &str = "policies-use-no-entity";
    const CONCERN: &str = "azimuth/structure/policies.toml";
    let concern = forbidden_reference(ID, "{ kind = \"policy\" }", "{ kind = \"entity\" }");
    let repo = desk_with(
        &format!("include = [\"{CONCERN}\"]\n{MANAGED}"),
        "",
        "",
        &[(CONCERN, &concern)],
        &graph_of(&[("policy:LoanPolicy", "entity:Loan"), ("policy:DatePolicy", "shared:Money")]),
    );
    let output = lint(&repo, 1);
    rule_reports(&output, ID, &["policy:LoanPolicy"], &["policy:DatePolicy"]);
}

// behavior-alpha-14-structure: A `not_in` test that names `extension_points` reads the entries of the structure profile and of its concern files
#[test]
fn not_in_reads_the_extension_points_of_every_file() {
    const ID: &str = "only-extension-points";
    const CONCERN: &str = "azimuth/structure/points.toml";
    let rows = [("Own", "Desk.ISeeder"), ("Included", "Desk.IClock"), ("Foreign", "Desk.IMail")];
    let repo = desk_with(
        &format!("include = [\"{CONCERN}\"]\nextension_points = [\"Desk.ISeeder\"]\n{MANAGED}"),
        "",
        &format!("{HTTP_FACT}{}", forbidden_rows(ID, "{ api = { not_in = \"extension_points\" } }")),
        &[(CONCERN, "extension_points = [\"Desk.IClock\"]\n")],
        &rows_of_slices(&rows.map(|(name, api)| (name, json!({ "api": api })))),
    );
    let output = lint(&repo, 1);
    rule_reports(&output, ID, &["slice:Foreign"], &["slice:Own", "slice:Included"]);
}

// behavior-alpha-14-structure: A rule runs only against the document of the builder of its own structure profile
#[test]
fn a_rule_runs_only_against_its_own_builder() {
    const ID: &str = "shared-code-stands-alone";
    let document = |area: &str| {
        let file = |name: &str| format!("{area}/shared/{name}.txt");
        let shared = |name: &str| {
            json!({ "name": name, "kind": "shared", "role": "shared", "files": [{ "file": file(name), "first_line": 1, "last_line": 2 }] })
        };
        graph_document(json!({
            "units": [shared("Money"), shared("Text")],
            "references": [{ "from": "Money", "to": "Text", "file": file("Money"), "line": 1 }]
        }))
    };
    let repo = Repo::two_areas_with_graphs(&document("api"), &document("website"));
    let profile = |area: &str, rules: &str| {
        format!("{MANAGED}\n{}\n{GRAPH_KINDS}{rules}", graph_builder_table(&format!("--document ../{area}.json")))
    };
    let forbids = forbidden_reference(ID, "{ role = \"shared\" }", "{ role = \"shared\" }");
    repo.write("azimuth/structure/api.toml", &profile("api", &forbids));
    repo.write("azimuth/structure/website.toml", &profile("website", ""));
    repo.commit_all("a rule for the api alone");
    let output = lint(&repo, 1);
    reported(&output, "api/shared/Money.txt", &says(ID));
    not_reported(&output, "website/shared/Money.txt", &says(ID));
}

// The `fact` rules

/// One slice for each row, with that one row of `low_level_http` at its line 4.
fn rows_of_slices(rows: &[(&str, serde_json::Value)]) -> serde_json::Value {
    let specs: Vec<String> = rows.iter().map(|(name, _)| format!("slice:{name}")).collect();
    let units: Vec<serde_json::Value> = specs.iter().map(|spec| unit(spec)).collect();
    let facts: Vec<serde_json::Value> = rows
        .iter()
        .zip(&specs)
        .map(|((name, columns), spec)| json!({ "unit": name, "file": file_of(spec), "line": 4, "columns": columns }))
        .collect();
    graph(&units, &[], json!({ "facts": { "low_level_http": facts } }))
}

/// Runs the rules over the declared fact against these rows.
fn lint_rows(rules: &str, rows: &[(&str, serde_json::Value)]) -> Output {
    lint(&desk(&format!("{HTTP_FACT}{rules}"), &rows_of_slices(rows)), 1)
}

fn row<'a>(name: &'a str, api: &str) -> (&'a str, serde_json::Value) {
    (name, json!({ "api": api }))
}

// behavior-alpha-14-structure: A `required` rule with `fact` reports each row of the fact that does not meet `where`
#[test]
fn a_required_fact_rule_reports_each_row_that_does_not_meet_where() {
    const ID: &str = "routes-are-literal";
    let tail = rule(ID, "required = { fact = \"low_level_http\", where = [{ form = \"literal\" }] }");
    let output = lint_rows(
        &tail,
        &[
            ("Lend", json!({ "form": "literal" })),
            ("Return", json!({ "form": "variable" })),
            ("Renew", json!({ "form": "call" })),
        ],
    );
    rule_reports(&output, ID, &["slice:Return", "slice:Renew"], &["slice:Lend"]);
}

// behavior-alpha-14-structure: An `allowed` rule over a fact reports each value of `column` that is not in `values`
#[test]
fn an_allowed_fact_rule_reports_each_value_outside_the_list() {
    const ID: &str = "known-calls";
    let tail = rule(ID, "allowed = { fact = \"low_level_http\", column = \"api\", values = [\"Send\", \"Connect\"] }");
    let output = lint_rows(&tail, &[row("Lend", "Send"), row("Return", "Listen"), row("Renew", "Connect"), row("Reserve", "Bind")]);
    rule_reports(&output, ID, &["slice:Return", "slice:Reserve"], &["slice:Lend", "slice:Renew"]);
}

// behavior-alpha-14-structure: In an `allowed` rule over a fact, a row that `where` does not pick is not judged
#[test]
fn an_allowed_fact_rule_judges_only_the_picked_rows() {
    const ID: &str = "known-literal-calls";
    let tail = rule(
        ID,
        "allowed = { fact = \"low_level_http\", column = \"api\", values = [\"Send\"], where = [{ form = \"literal\" }] }",
    );
    let output = lint_rows(
        &tail,
        &[
            ("Lend", json!({ "api": "Listen", "form": "literal" })),
            ("Return", json!({ "api": "Listen", "form": "variable" })),
        ],
    );
    rule_reports(&output, ID, &["slice:Lend"], &["slice:Return"]);
}

// behavior-alpha-14-structure: A test of one column in `where` compares it for equality or with a list
#[test]
fn a_column_is_compared_for_equality_or_with_a_list() {
    const EQUAL: &str = "no-listen";
    const LIST: &str = "no-bind-or-accept";
    const IN: &str = "no-connect";
    let tail = format!(
        "{}{}{}",
        forbidden_rows(EQUAL, "{ api = \"Listen\" }"),
        forbidden_rows(LIST, "{ api = [\"Bind\", \"Accept\"] }"),
        forbidden_rows(IN, "{ api = { in = [\"Connect\"] } }"),
    );
    let output = lint_rows(
        &tail,
        &[row("Lend", "Listen"), row("Return", "Bind"), row("Renew", "Accept"), row("Reserve", "Connect"), row("Fine", "ListenAll")],
    );
    rule_reports(&output, EQUAL, &["slice:Lend"], &["slice:Return", "slice:Fine"]);
    rule_reports(&output, LIST, &["slice:Return", "slice:Renew"], &["slice:Lend", "slice:Reserve"]);
    rule_reports(&output, IN, &["slice:Reserve"], &["slice:Lend", "slice:Fine"]);
}

// behavior-alpha-14-structure: A `glob` test in `where` matches the path that the column holds
#[test]
fn a_glob_matches_the_path_of_the_column() {
    const ID: &str = "no-infra-targets";
    let output = lint_rows(
        &forbidden_rows(ID, "{ target = { glob = \"infra/**\" } }"),
        &[
            ("Lend", json!({ "target": "infra/net/Socket.txt" })),
            ("Return", json!({ "target": "shared/infra.txt" })),
        ],
    );
    rule_reports(&output, ID, &["slice:Lend"], &["slice:Return"]);

    const BY_FILE: &str = "no-calls-in-lend";
    let output = lint_rows(
        &forbidden_rows(BY_FILE, "{ file = { glob = \"desk/L*.txt\" } }"),
        &[row("Lend", "Send"), row("Return", "Send")],
    );
    rule_reports(&output, BY_FILE, &["slice:Lend"], &["slice:Return"]);
}

fn units_in(file: &str, names: &[&str]) -> Vec<serde_json::Value> {
    names.iter().map(|name| unit_in(&format!("shared:{name}"), file)).collect()
}

// behavior-alpha-14-structure: An `above` or `below` test in `where` compares a number
#[test]
fn above_and_below_compare_a_number() {
    const ABOVE: &str = "at-most-two-units";
    const BELOW: &str = "at-least-two-units";
    let over_units = |id: &str, test: &str| rule(id, &format!("forbidden = {{ fact = \"file_units\", where = [{{ units = {{ {test} }} }}] }}"));
    let mut all = units_in("shared/One.txt", &["A"]);
    all.extend(units_in("shared/Two.txt", &["B", "C"]));
    all.extend(units_in("shared/Three.txt", &["D", "E", "F"]));
    let tail = format!("{}{}", over_units(ABOVE, "above = 2"), over_units(BELOW, "below = 2"));
    let output = lint(&desk(&tail, &graph(&all, &[], json!({}))), 1);
    reported(&output, "shared/Three.txt", &says(ABOVE));
    not_reported(&output, "shared/Two.txt", &says(ABOVE));
    not_reported(&output, "shared/One.txt", &says(ABOVE));
    reported(&output, "shared/One.txt", &says(BELOW));
    not_reported(&output, "shared/Two.txt", &says(BELOW));
    not_reported(&output, "shared/Three.txt", &says(BELOW));
}

// behavior-alpha-14-structure: A `not_in` test that holds a text reads the list of that name at the top of the structure profile
#[test]
fn not_in_reads_the_named_list() {
    const ID: &str = "only-extension-points";
    let repo = desk_with(
        &format!("extension_points = [\"Desk.ISeeder\"]\n{MANAGED}"),
        "",
        &format!("{HTTP_FACT}{}", forbidden_rows(ID, "{ api = { not_in = \"extension_points\" } }")),
        &[],
        &rows_of_slices(&[row("Lend", "Desk.ISeeder"), row("Return", "Desk.IMail")]),
    );
    let output = lint(&repo, 1);
    rule_reports(&output, ID, &["slice:Return"], &["slice:Lend"]);
}

// behavior-alpha-14-structure: An `outside_folder_of_file` test matches a path outside the folder of the row's file
#[test]
fn outside_folder_of_file_matches_a_path_outside() {
    const ID: &str = "targets-stay-in-the-folder";
    let output = lint_rows(
        &forbidden_rows(ID, "{ target = { outside_folder_of_file = true } }"),
        &[
            ("Lend", json!({ "target": "desk/Helper.txt" })),
            ("Renew", json!({ "target": "desk/parts/Helper.txt" })),
            ("Return", json!({ "target": "shared/Helper.txt" })),
            ("Reserve", json!({ "target": "desk-old/Helper.txt" })),
        ],
    );
    rule_reports(&output, ID, &["slice:Return", "slice:Reserve"], &["slice:Lend", "slice:Renew"]);
}

// behavior-alpha-14-structure: A `where` table with two column tests matches a row only when the row meets both
#[test]
fn a_table_of_two_tests_needs_both() {
    const ID: &str = "no-variable-listen";
    let output = lint_rows(
        &forbidden_rows(ID, "{ api = \"Listen\", form = \"variable\" }"),
        &[
            ("Lend", json!({ "api": "Listen", "form": "variable" })),
            ("Return", json!({ "api": "Listen", "form": "literal" })),
            ("Renew", json!({ "api": "Send", "form": "variable" })),
        ],
    );
    rule_reports(&output, ID, &["slice:Lend"], &["slice:Return", "slice:Renew"]);
}

// behavior-alpha-14-structure: With `in_roles` a `fact` rule judges only the rows of units of those roles
#[test]
fn in_roles_keeps_the_rows_of_those_roles() {
    const ID: &str = "tests-open-no-socket";
    let specs = ["slice:Lend", "test:LendTests", "harness:Scene"];
    let rows: Vec<serde_json::Value> = specs
        .iter()
        .map(|spec| json!({ "unit": name_of(spec), "file": file_of(spec), "line": 4, "columns": { "api": "Socket" } }))
        .collect();
    let document = graph(&units(&specs), &[], json!({ "facts": { "low_level_http": rows } }));
    let tail = rule(ID, "forbidden = { fact = \"low_level_http\", in_roles = [\"test\", \"apparatus\"] }");
    let output = lint(&desk(&format!("{HTTP_FACT}{tail}"), &document), 1);
    rule_reports(&output, ID, &["test:LendTests", "harness:Scene"], &["slice:Lend"]);
}

// The built-in facts

// behavior-alpha-14-structure: A rule over the built-in fact `file_units` reports a file that holds more units than the rule allows
#[test]
fn a_rule_over_file_units_reports_a_file_with_too_many() {
    const ID: &str = "one-unit-per-file";
    let mut all = units_in("shared/One.txt", &["A"]);
    all.extend(units_in("shared/Two.txt", &["B", "C"]));
    let tail = rule(ID, "forbidden = { fact = \"file_units\", where = [{ file = { glob = \"**/*.txt\" }, units = { above = 1 } }] }");
    let output = lint(&desk(&tail, &graph(&all, &[], json!({}))), 1);
    reported(&output, "shared/Two.txt", &says(ID));
    not_reported(&output, "shared/One.txt", &says(ID));
}

// behavior-alpha-14-structure: Two units in one file give no finding when no rule of the structure profile asks for one unit per file
#[test]
fn two_units_in_one_file_are_no_finding_of_the_core() {
    let all = units_in("shared/Two.txt", &["B", "C"]);
    let output = lint(&desk("", &graph(&all, &[], json!({}))), 0);
    assert!(lines_about(&output, "shared/Two.txt", "").is_empty(), "{}", output.text());
}

// behavior-alpha-14-structure: A rule over the built-in fact `package` reports a package of a project that the rule does not allow
#[test]
fn a_rule_over_package_reports_a_package_that_is_not_allowed() {
    const ID: &str = "desk-tests-packages";
    let package = |file: &str, project: &str, name: &str| json!({ "file": file, "line": 3, "columns": { "project": project, "package": name } });
    let document = graph(
        &[],
        &[],
        json!({ "facts": { "package": [
            package("projects/Tests.txt", "Desk.Tests", "Moq"),
            package("projects/Runner.txt", "Desk.Tests", "xunit"),
            package("projects/Desk.txt", "Desk.Api", "Moq")
        ] } }),
    );
    let tail = rule(
        ID,
        "allowed = { fact = \"package\", column = \"package\", values = [\"xunit\"], where = [{ project = \"Desk.Tests\" }] }",
    );
    let output = lint(&desk(&tail, &document), 1);
    reported(&output, "projects/Tests.txt", &says(ID));
    not_reported(&output, "projects/Runner.txt", &says(ID));
    not_reported(&output, "projects/Desk.txt", &says(ID));
}

// Rules without planted cases

/// A line of the output about the rule, at the file that holds it.
fn profile_finding(output: &Output, id: &str) {
    reported(output, GRAPH_PROFILE, id);
}

fn no_profile_finding(output: &Output, id: &str) {
    not_reported(output, GRAPH_PROFILE, id);
}

const NEVER_MATCHES: &str = "forbidden = { reference = { from = { kind = \"policy\" }, to = { kind = \"entity\" } } }";

// behavior-alpha-14-structure: A rule with no `level` and no planted case is a finding that stops the merge, also with no managed folder
// behavior-alpha-14-structure: A rule with no `level` and no `planted` key is reported by `azimuth structure lint`
#[test]
fn an_enforced_rule_without_planted_cases_is_a_finding() {
    const ID: &str = "policies-use-no-entity";
    for top in [MANAGED, ""] {
        let repo = desk_with(top, "", &rule(ID, NEVER_MATCHES), &[], &graph(&[], &[], json!({})));
        let output = lint(&repo, 1);
        profile_finding(&output, ID);
    }
}

// behavior-alpha-14-structure: A rule with `level = "warn"` and no planted case gives no finding for the missing case
#[test]
fn a_rule_that_warns_needs_no_planted_case() {
    const ID: &str = "policies-use-no-entity";
    let tail = rule(ID, &format!("level = \"warn\"\n{NEVER_MATCHES}"));
    let output = lint(&desk(&tail, &graph(&[], &[], json!({}))), 0);
    no_profile_finding(&output, ID);
}

// Planted cases

const PLANTED_ID: &str = "slices-use-no-harness";
const PLANTED_FOLDER: &str = "azimuth/structure/planted/slices-use-no-harness";
const PLANTED_CASE: &str = "azimuth/structure/planted/slices-use-no-harness/call.txt";
const PLANTED_PATH: &str = "desk/planted/PlantedCall.txt";

fn planted_rule(id: &str, folder: &str) -> String {
    rule(
        id,
        &format!("forbidden = {{ reference = {{ from = {{ kind = \"slice\" }}, to = {{ role = \"apparatus\" }} }} }}\nplanted = \"{folder}\""),
    )
}

fn case(path: &str) -> String {
    format!("// azimuth-planted path={path}\nthe slice opens the scene\n")
}

/// What the builder adds while the case stands at `path`: a slice `name` there that uses the
/// harness, and calls another slice.
fn found_in_case(name: &str, path: &str) -> serde_json::Value {
    let spec = format!("slice:{name}");
    let from = |to: &str| json!({ "from": name, "to": to, "file": path, "line": 2 });
    json!({ "units": [unit_in(&spec, path)], "references": [from("Scene"), from("Lend")] })
}

/// The tree of the planted tests: a slice and a harness, with no broken rule.
fn sound_tree() -> serde_json::Value {
    graph(&units(&["slice:Lend", "harness:Scene"]), &[], json!({}))
}

/// The desk whose rule has this planted case. The builder reports the case while it stands at
/// `PLANTED_PATH`, when `reports` is true.
fn planted_desk(top: &str, case_text: &str, reports: bool) -> Repo {
    let add = if reports { format!(" --add {PLANTED_PATH} ../add.json") } else { format!(" --add {PLANTED_PATH} ../none.json") };
    let repo = desk_with(top, &add, &planted_rule(PLANTED_ID, PLANTED_FOLDER), &[(PLANTED_CASE, case_text)], &sound_tree());
    repo.write_graph("add.json", &found_in_case("PlantedCall", PLANTED_PATH));
    repo.write_graph("none.json", &json!({}));
    repo
}

/// The paths that stood in the tree at each start of the builder, with their texts.
fn planted_in_runs(repo: &Repo) -> Vec<Vec<(String, String)>> {
    repo.graph_builder_starts()
        .iter()
        .map(|start| {
            start["planted"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|entry| Some((entry["path"].as_str()?.to_string(), entry["text"].as_str()?.to_string())))
                .collect()
        })
        .collect()
}

// behavior-alpha-14-structure: For each file under `planted`, structure lint writes the file at the path that its `azimuth-planted path=<path>` line names and runs the graph builder
#[test]
fn a_planted_case_is_written_at_its_path_for_a_run_of_the_builder() {
    let repo = planted_desk(MANAGED, &case(PLANTED_PATH), true);
    lint(&repo, 0);
    let runs = planted_in_runs(&repo);
    let written: Vec<&(String, String)> = runs.iter().flatten().collect();
    assert_eq!(written.len(), 1, "{runs:#?}");
    assert_eq!(written[0].0, PLANTED_PATH);
    assert!(written[0].1.contains("the slice opens the scene"), "{runs:#?}");
}

/// A desk with two rules, each with one planted case, whose builder reports both.
fn desk_with_two_cases() -> (Repo, [&'static str; 2]) {
    const SECOND_ID: &str = "slices-use-no-harness-either";
    const SECOND_FOLDER: &str = "azimuth/structure/planted/second";
    const SECOND_PATH: &str = "desk/SecondCall.txt";
    let tail = format!("{}{}", planted_rule(PLANTED_ID, PLANTED_FOLDER), planted_rule(SECOND_ID, SECOND_FOLDER));
    let repo = desk_with(
        MANAGED,
        &format!(" --add {PLANTED_PATH} ../add.json --add {SECOND_PATH} ../second.json"),
        &tail,
        &[(PLANTED_CASE, &case(PLANTED_PATH)), ("azimuth/structure/planted/second/call.txt", &case(SECOND_PATH))],
        &sound_tree(),
    );
    repo.write_graph("add.json", &found_in_case("PlantedCall", PLANTED_PATH));
    repo.write_graph("second.json", &found_in_case("SecondCall", SECOND_PATH));
    (repo, [PLANTED_PATH, SECOND_PATH])
}

// behavior-alpha-14-structure: All planted cases stand in the tree in the same run of the builder
#[test]
fn all_planted_cases_stand_in_one_run() {
    let (repo, paths) = desk_with_two_cases();
    lint(&repo, 0);
    let runs = planted_in_runs(&repo);
    let with_cases: Vec<Vec<&str>> = runs
        .iter()
        .filter(|run| !run.is_empty())
        .map(|run| run.iter().map(|(path, _)| path.as_str()).collect())
        .collect();
    assert_eq!(with_cases, [paths.to_vec()], "{runs:#?}");
}

// behavior-alpha-14-structure: `azimuth structure lint` with planted cases runs the builder one time more than the run that judges the tree
#[test]
fn planted_cases_cost_one_more_run_of_the_builder() {
    let without = desk("", &sound_tree());
    lint(&without, 0);
    assert_eq!(without.graph_builder_starts().len(), 1);

    let (with, _) = desk_with_two_cases();
    lint(&with, 0);
    let runs = planted_in_runs(&with);
    assert_eq!(runs.len(), 2, "{runs:#?}");
    assert_eq!(runs.iter().filter(|run| run.is_empty()).count(), 1, "{runs:#?}");
}

// behavior-alpha-14-structure: After `azimuth structure lint` the tree holds no planted file
#[test]
fn the_planted_files_are_removed() {
    for reports in [true, false] {
        let repo = planted_desk(MANAGED, &case(PLANTED_PATH), reports);
        lint(&repo, if reports { 0 } else { 1 });
        assert!(planted_in_runs(&repo).iter().any(|run| !run.is_empty()), "the case was never written");
        assert!(!repo.path(PLANTED_PATH).exists());
        assert!(!repo.path("desk/planted").exists(), "the folder made for the case stays");
        assert_eq!(repo.git(&["status", "--porcelain", "--untracked-files=all"]), "");
        assert_eq!(repo.read(PLANTED_CASE), case(PLANTED_PATH));
    }
}

/// Sends the signal while the builder runs with the planted case in the tree.
fn stop_lint_with(signal: &str) {
    let repo = desk_with(
        MANAGED,
        &format!(" --hang-when {PLANTED_PATH} ../hanging"),
        &planted_rule(PLANTED_ID, PLANTED_FOLDER),
        &[(PLANTED_CASE, &case(PLANTED_PATH))],
        &sound_tree(),
    );
    let mut command = repo.azimuth_command(&LINT);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut child = command.spawn().expect("azimuth starts");
    let started = Instant::now();
    while !repo.beside("hanging").exists() {
        let ended = child.try_wait().unwrap();
        assert!(ended.is_none(), "azimuth ended with {ended:?} before the builder saw the planted case");
        if started.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            panic!("the builder never saw the planted case");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(repo.path(PLANTED_PATH).exists());
    let sent = std::process::Command::new("kill").args([signal, &child.id().to_string()]).status().unwrap();
    assert!(sent.success());
    let stopped = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if stopped.elapsed() > Duration::from_secs(40) {
            let _ = child.kill();
            panic!("azimuth did not end after {signal}");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(!status.success(), "a stopped lint ended with success");
    assert!(!repo.path(PLANTED_PATH).exists(), "{signal} left the planted file");
    assert!(!repo.path("desk/planted").exists(), "{signal} left the folder made for the case");
    assert_eq!(repo.git(&["status", "--porcelain", "--untracked-files=all"]), "");
}

// behavior-alpha-14-structure: A stopped `azimuth structure lint` leaves no planted file
#[test]
fn a_stopped_lint_leaves_no_planted_file() {
    stop_lint_with("-INT");
    stop_lint_with("-TERM");
}

// behavior-alpha-14-structure: A finding at the path of a planted case is not listed and stops no merge
#[test]
fn a_finding_at_a_planted_path_is_only_the_proof() {
    let repo = planted_desk(MANAGED, &case(PLANTED_PATH), true);
    let output = lint(&repo, 0);
    assert!(planted_in_runs(&repo).iter().any(|run| !run.is_empty()), "the case was never written");
    assert!(!output.stdout.contains(PLANTED_PATH), "{}", output.text());
    no_profile_finding(&output, PLANTED_ID);
}

// behavior-alpha-14-structure: A planted case whose path already holds a file is a finding
// behavior-alpha-14-structure: The file at such a path is left as it was
#[test]
fn a_planted_path_that_holds_a_file_is_a_finding_and_is_not_written() {
    const OWN: &str = "the desk's own file\n";
    let repo = planted_desk(MANAGED, &case(PLANTED_PATH), false);
    repo.write(PLANTED_PATH, OWN);
    repo.commit_all("a file where the case would stand");
    let output = lint(&repo, 1);
    profile_finding(&output, PLANTED_ID);
    assert_eq!(repo.read(PLANTED_PATH), OWN);
    for (_, text) in planted_in_runs(&repo).into_iter().flatten() {
        assert_eq!(text, OWN, "the case was written over the file");
    }
}

// behavior-alpha-14-structure: A file of the `planted` folder whose first line names no path is a finding
#[test]
fn a_case_that_names_no_path_is_a_finding() {
    let repo = planted_desk(MANAGED, &case(PLANTED_PATH), true);
    lint(&repo, 0);
    for text in ["the slice opens the scene\n".to_string(), format!("the slice opens the scene\n{}", case(PLANTED_PATH))] {
        repo.write(PLANTED_CASE, &text);
        let output = lint(&repo, 1);
        profile_finding(&output, PLANTED_ID);
        assert!(!repo.path(PLANTED_PATH).exists());
    }
}

// behavior-alpha-14-structure: A file of the `planted` folder whose first line names a path that leaves the repository is a finding
#[test]
fn a_case_whose_path_leaves_the_repository_is_a_finding() {
    for path in ["../escaped.txt", "desk/../../escaped.txt"] {
        let repo = planted_desk(MANAGED, &case(path), false);
        let output = lint(&repo, 1);
        profile_finding(&output, PLANTED_ID);
        assert!(!repo.beside("escaped.txt").exists(), "the case was written outside the repository");
    }
}

// behavior-alpha-14-structure: A planted case that is not written stops the merge also where no folder is managed
#[test]
fn a_case_that_is_not_written_stops_the_merge_everywhere() {
    let repo = planted_desk("", &case("../escaped.txt"), false);
    let output = lint(&repo, 1);
    profile_finding(&output, PLANTED_ID);
}

// behavior-alpha-14-structure: A planted case that its rule does not report makes `azimuth structure lint` fail also where no folder is managed
#[test]
fn a_case_that_is_not_reported_fails_everywhere() {
    let proven = planted_desk("", &case(PLANTED_PATH), true);
    lint(&proven, 0);
    let unproven = planted_desk("", &case(PLANTED_PATH), false);
    lint(&unproven, 1);
}

// behavior-alpha-14-structure: A planted case that is not reported is a finding of `azimuth structure lint`
#[test]
fn a_case_that_its_rule_does_not_report_is_a_finding() {
    let repo = planted_desk(MANAGED, &case(PLANTED_PATH), false);
    let output = lint(&repo, 1);
    profile_finding(&output, PLANTED_ID);

    // Another rule that reports the file does not prove this one.
    const OTHER: &str = "slices-use-shared-code";
    let other = rule(OTHER, "level = \"warn\"\nallowed = { reference = { from = { kind = \"slice\" }, to = { role = \"shared\" } } }");
    let calls_only = format!(
        "{}{other}",
        rule(
            PLANTED_ID,
            &format!("forbidden = {{ reference = {{ from = {{ kind = \"slice\" }}, to = {{ kind = \"entity\" }} }} }}\nplanted = \"{PLANTED_FOLDER}\""),
        )
    );
    let repo = desk_with(
        MANAGED,
        &format!(" --add {PLANTED_PATH} ../add.json"),
        &calls_only,
        &[(PLANTED_CASE, &case(PLANTED_PATH))],
        &sound_tree(),
    );
    repo.write_graph("add.json", &found_in_case("PlantedCall", PLANTED_PATH));
    let output = lint(&repo, 1);
    profile_finding(&output, PLANTED_ID);
    no_profile_finding(&output, OTHER);

    // Each case of the folder is proven on its own.
    const UNREPORTED: &str = "azimuth/structure/planted/slices-use-no-harness/quiet.txt";
    let repo = planted_desk(MANAGED, &case(PLANTED_PATH), true);
    repo.write(UNREPORTED, &case("desk/Quiet.txt"));
    let output = lint(&repo, 1);
    profile_finding(&output, PLANTED_ID);
}

// Managed folders and levels

/// The desk with the planted rule, proven by its case, whose tree breaks the rule in `desk/Lend.txt`.
fn desk_with_a_broken_proven_rule(top: &str) -> Repo {
    let repo = planted_desk(top, &case(PLANTED_PATH), true);
    repo.write_graph("graph.json", &graph_of(&[("slice:Lend", "harness:Scene")]));
    repo
}

// behavior-alpha-14-structure: A rule with `level = "review"` gives no finding of its own
#[test]
fn a_rule_that_a_reviewer_judges_gives_no_finding() {
    const ID: &str = "slices-are-named-for-the-action";
    let tail = rule(ID, "level = \"review\"\nauthor_guide = \"Name the slice for what the caller does.\"\nreviewer_guide = \"Would the caller recognize the name?\"");
    let output = lint(&desk(&tail, &graph_of(&[("slice:Lend", "shared:Money")])), 0);
    assert!(!output.stdout.contains(ID), "{}", output.text());
    assert!(!output.stdout.contains(&says(ID)), "{}", output.text());
}

// behavior-alpha-14-structure: A broken rule inside a managed folder ends `azimuth structure lint` with status 1
#[test]
fn a_broken_rule_inside_a_managed_folder_fails() {
    let repo = desk_with_a_broken_proven_rule("managed = [\"desk\"]\n");
    let output = lint(&repo, 1);
    rule_reports(&output, PLANTED_ID, &["slice:Lend"], &[]);
    no_profile_finding(&output, PLANTED_ID);
}

// behavior-alpha-14-structure: A broken rule outside the managed folders is shown, and the command ends with status 0
#[test]
fn a_broken_rule_outside_the_managed_folders_only_warns() {
    let repo = desk_with_a_broken_proven_rule("managed = [\"shared\"]\n");
    let output = lint(&repo, 0);
    rule_reports(&output, PLANTED_ID, &["slice:Lend"], &[]);
}

// behavior-alpha-14-structure: A structure profile with no `managed` has no finding about code that stops a merge
#[test]
fn without_managed_no_finding_about_code_stops_a_merge() {
    let repo = desk_with_a_broken_proven_rule("");
    repo.write_graph("graph.json", &graph_of(&[("slice:Lend", "harness:Scene"), ("shared:Jobs", "slice:Return")]));
    let output = lint(&repo, 0);
    rule_reports(&output, PLANTED_ID, &["slice:Lend"], &[]);
    reported(&output, "shared/Jobs.txt", CORE_SAYS);
}

// behavior-alpha-14-structure: With `managed = ["."]` a finding anywhere in the area stops the merge
#[test]
fn managing_the_whole_area_stops_the_merge_anywhere() {
    for from in ["slice:Return", "shared:Money", "policy:LoanPolicy", "loose:Script", "setup:LoansSetup"] {
        let output = lint(&desk("", &graph_of(&[(from, "slice:Lend")])), 1);
        reported(&output, &file_of(from), CORE_SAYS);
    }
}

// behavior-alpha-14-structure: A broken rule with `level = "warn"` inside a managed folder is shown, and the command ends with status 0
#[test]
fn a_broken_rule_that_warns_fails_nothing() {
    const ID: &str = "policies-use-no-entity";
    let tail = rule(ID, &format!("level = \"warn\"\n{NEVER_MATCHES}"));
    let output = lint(&desk(&tail, &graph_of(&[("policy:LoanPolicy", "entity:Loan")])), 0);
    rule_reports(&output, ID, &["policy:LoanPolicy"], &[]);
}

// behavior-alpha-14-structure: `azimuth structure lint` with no finding that stops a merge ends with status 0
#[test]
fn a_lint_with_nothing_that_stops_a_merge_ends_with_status_0() {
    const ID: &str = "policies-use-no-entity";
    let warns = rule(ID, &format!("level = \"warn\"\n{NEVER_MATCHES}"));
    lint(&desk(&warns, &graph_of(&[("slice:Lend", "shared:Money")])), 0);

    let outside = desk_with("managed = [\"shared\"]\n", "", "", &[], &graph_of(&[("slice:Return", "slice:Lend")]));
    reported(&lint(&outside, 0), "desk/Return.txt", CORE_SAYS);

    let warned = lint(&desk(&warns, &graph_of(&[("policy:LoanPolicy", "entity:Loan")])), 0);
    rule_reports(&warned, ID, &["policy:LoanPolicy"], &[]);
}

// The `structure-lint-1` document

const CORE_ID: &str = "only-tests-apparatus-and-global-units-reference-an-operation";

/// The findings of `azimuth structure lint --json`.
fn lint_json(repo: &Repo, status: i32) -> Vec<serde_json::Value> {
    let output = repo.azimuth(&["structure", "lint", "--json"]);
    output.expect_status(status);
    let document = output.json();
    assert_eq!(document["format"], "structure-lint-1", "{document:#}");
    assert_no_null(&document, "structure-lint-1");
    document["findings"].as_array().cloned().unwrap_or_else(|| panic!("no findings list: {document:#}"))
}

fn of_rule<'a>(findings: &'a [serde_json::Value], id: &str) -> &'a serde_json::Value {
    let found: Vec<&serde_json::Value> = findings.iter().filter(|finding| finding["rule"] == id).collect();
    assert_eq!(found.len(), 1, "not one finding of the rule `{id}`: {findings:#?}");
    found[0]
}

/// The line of the `[[rule]]` that holds this id, counted from 1.
fn rule_line(repo: &Repo, file: &str, id: &str) -> u64 {
    let text = repo.read(file);
    let lines: Vec<&str> = text.lines().collect();
    let held = lines.iter().position(|line| *line == format!("id = \"{id}\"")).unwrap_or_else(|| panic!("no rule `{id}` in {file}"));
    let start = lines[..held].iter().rposition(|line| *line == "[[rule]]").expect("the start of the rule");
    start as u64 + 1
}

// behavior-alpha-14-structure: `azimuth structure lint --json` prints a `structure-lint-1` document whose `findings` each hold `rule`, `file`, `line`, `message` and `stops_merge`
#[test]
fn the_json_document_holds_each_finding_with_its_fields() {
    let document = graph_of(&[("slice:Return", "slice:Lend"), ("shared:Jobs", "slice:Renew")]);
    let findings = lint_json(&desk_with("managed = [\"desk\"]\n", "", "", &[], &document), 1);
    assert_eq!(findings.len(), 2, "{findings:#?}");
    for finding in &findings {
        let mut fields: Vec<&str> = finding.as_object().expect("a finding is an object").keys().map(String::as_str).collect();
        fields.sort_unstable();
        assert_eq!(fields, ["file", "line", "message", "rule", "stops_merge"], "{finding:#}");
        assert!(finding["message"].as_str().is_some_and(|message| message.contains(CORE_SAYS)), "{finding:#}");
    }
    for (file, stops_merge) in [("desk/Return.txt", true), ("shared/Jobs.txt", false)] {
        let at = findings_at(&findings, file, Some(3));
        assert_eq!(at.len(), 1, "{findings:#?}");
        assert_eq!(at[0]["stops_merge"], stops_merge, "{findings:#?}");
    }
}

// behavior-alpha-14-structure: The `rule` of a finding of a profile rule is the rule's id
#[test]
fn a_finding_of_a_profile_rule_has_the_rules_id() {
    const ID: &str = "policies-use-no-entity";
    let tail = rule(ID, &format!("level = \"warn\"\n{NEVER_MATCHES}"));
    let findings = lint_json(&desk(&tail, &graph_of(&[("policy:LoanPolicy", "entity:Loan")])), 0);
    assert_eq!(of_rule(&findings, ID)["file"], "policy/LoanPolicy.txt", "{findings:#?}");
}

// behavior-alpha-14-structure: The finding of the core rule has `rule` `only-tests-apparatus-and-global-units-reference-an-operation`
#[test]
fn the_finding_of_the_core_rule_has_its_id() {
    let findings = lint_json(&desk("", &graph_of(&[("slice:Return", "slice:Lend")])), 1);
    assert_eq!(of_rule(&findings, CORE_ID)["file"], "desk/Return.txt", "{findings:#?}");
}

/// The one finding with this `rule` names the rule of the profile in its message.
fn names_the_rule(findings: &[serde_json::Value], id: &str, named: &str) {
    let finding = of_rule(findings, id);
    assert!(finding["message"].as_str().is_some_and(|message| message.contains(named)), "{finding:#}");
}

// behavior-alpha-14-structure: The finding for a rule without planted cases has `rule` `an-enforced-rule-has-planted-cases`, and its `message` names the rule
#[test]
fn the_finding_about_missing_cases_has_its_id() {
    const ID: &str = "policies-use-no-entity";
    let findings = lint_json(&desk(&rule(ID, NEVER_MATCHES), &graph(&[], &[], json!({}))), 1);
    names_the_rule(&findings, "an-enforced-rule-has-planted-cases", ID);
}

// behavior-alpha-14-structure: The finding for a planted case that its rule does not report has `rule` `a-planted-case-is-reported`, and its `message` names the rule
#[test]
fn the_finding_about_an_unreported_case_has_its_id() {
    let findings = lint_json(&planted_desk(MANAGED, &case(PLANTED_PATH), false), 1);
    names_the_rule(&findings, "a-planted-case-is-reported", PLANTED_ID);
}

// behavior-alpha-14-structure: The finding for a planted case that is not written has `rule` `a-planted-case-is-written`, and its `message` names the rule
#[test]
fn the_finding_about_an_unwritten_case_has_its_id() {
    let findings = lint_json(&planted_desk(MANAGED, &case("../escaped.txt"), false), 1);
    names_the_rule(&findings, "a-planted-case-is-written", PLANTED_ID);
}

// behavior-alpha-14-structure: The `file` of a finding about a rule of the structure profile is the structure profile, and its `line` is where the `[[rule]]` starts
#[test]
fn a_finding_about_a_rule_stands_at_the_rule_in_the_profile() {
    const IDS: [&str; 2] = ["policies-use-no-entity", "policies-use-no-entity-either"];
    let repo = desk(&format!("{}{}", rule(IDS[0], NEVER_MATCHES), rule(IDS[1], NEVER_MATCHES)), &graph(&[], &[], json!({})));
    let findings = lint_json(&repo, 1);
    assert_eq!(findings.len(), 2, "{findings:#?}");
    for id in IDS {
        let line = rule_line(&repo, GRAPH_PROFILE, id);
        let at = findings_at(&findings, GRAPH_PROFILE, Some(line));
        assert!(at.len() == 1 && at[0]["file"] == GRAPH_PROFILE, "no finding at line {line}: {findings:#?}");
        assert!(at[0]["message"].as_str().is_some_and(|message| message.contains(&format!("`{id}`"))), "{findings:#?}");
    }
}

// behavior-alpha-14-structure: The `file` of a finding about a rule of a concern file is that concern file, and its `line` is where the `[[rule]]` starts
#[test]
fn a_finding_about_a_rule_stands_at_the_rule_in_its_concern_file() {
    const ID: &str = "policies-use-no-entity";
    const CONCERN: &str = "azimuth/structure/policies.toml";
    let concern = format!("# The rules of the policies.\n{}", rule(ID, NEVER_MATCHES));
    let repo = desk_with(&format!("include = [\"{CONCERN}\"]\n{MANAGED}"), "", "", &[(CONCERN, &concern)], &graph(&[], &[], json!({})));
    let findings = lint_json(&repo, 1);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(findings[0]["file"], CONCERN, "{findings:#?}");
    assert_eq!(findings[0]["line"], rule_line(&repo, CONCERN, ID), "{findings:#?}");
}

// behavior-alpha-14-structure: A finding of a `reference` rule has the `file` and `line` of the reference in the `from` unit
#[test]
fn a_finding_of_a_reference_rule_stands_at_the_reference() {
    const ID: &str = "policies-use-no-entity";
    let tail = rule(ID, &format!("level = \"warn\"\n{NEVER_MATCHES}"));
    let mut used = reference("policy:LoanPolicy", "entity:Loan");
    used["line"] = json!(7);
    let document = graph(&units(&["policy:LoanPolicy", "entity:Loan"]), &[used], json!({}));
    let findings = lint_json(&desk(&tail, &document), 0);
    let finding = of_rule(&findings, ID);
    assert_eq!(finding["file"], "policy/LoanPolicy.txt", "{finding:#}");
    assert_eq!(finding["line"], 7, "{finding:#}");
}

// behavior-alpha-14-structure: A finding about a whole unit has a `file` of the unit and no `line`
#[test]
fn a_finding_about_a_whole_unit_has_no_line() {
    const ID: &str = "slices-use-an-entity";
    let tail = rule(ID, "level = \"warn\"\nrequired = { reference = { from = { kind = \"slice\" }, to = { kind = \"entity\" } } }");
    let findings = lint_json(&desk(&tail, &graph(&units(&["slice:Return"]), &[], json!({}))), 0);
    let finding = of_rule(&findings, ID);
    assert_eq!(finding["file"], "desk/Return.txt", "{finding:#}");
    assert!(finding.get("line").is_none(), "{finding:#}");
}

// behavior-alpha-14-structure: With no finding, `findings` is an empty list
#[test]
fn a_document_with_no_finding_holds_an_empty_list() {
    let findings = lint_json(&desk("", &graph_of(&[("slice:Lend", "shared:Money")])), 0);
    assert!(findings.is_empty(), "{findings:#?}");
}

// The text output

const WARNS_ONLY: &str = "(warns only)";

/// One finding of the core rule at `desk/Return.txt` and one of a rule that warns at
/// `policy/LoanPolicy.txt`.
fn lint_two_findings(managed: &str, status: i32) -> Output {
    let warns = rule("policies-use-no-entity", &format!("level = \"warn\"\n{NEVER_MATCHES}"));
    let document = graph_of(&[("slice:Return", "slice:Lend"), ("policy:LoanPolicy", "entity:Loan")]);
    lint(&desk_with(managed, "", &warns, &[], &document), status)
}

fn line_at<'a>(output: &'a Output, file: &str) -> &'a str {
    let lines = lines_about(output, file, "");
    assert_eq!(lines.len(), 1, "not one finding at {file}:\n{}", output.text());
    lines[0].trim_end()
}

fn numbers_of_the_last_line(output: &Output) -> Vec<u32> {
    let last = output.stdout.lines().rfind(|line| !line.trim().is_empty()).expect("the text output has a last line");
    last.split(|c: char| !c.is_ascii_digit()).filter_map(|word| word.parse().ok()).collect()
}

// behavior-alpha-14-structure: The text output of `azimuth structure lint` ends the line of a finding that only warns with `(warns only)`
// behavior-alpha-14-structure: A finding that stops the merge has no such mark in the text output
#[test]
fn the_text_output_marks_only_the_finding_that_warns() {
    let output = lint_two_findings(MANAGED, 1);
    let warning = line_at(&output, "policy/LoanPolicy.txt");
    assert!(warning.ends_with(WARNS_ONLY), "{}", output.text());
    let stopping = line_at(&output, "desk/Return.txt");
    assert!(!stopping.contains(WARNS_ONLY), "{}", output.text());
}

// behavior-alpha-14-structure: The last line of the text output counts the findings and those that stop the merge
#[test]
fn the_last_line_counts_the_findings_and_those_that_stop_the_merge() {
    for (managed, status, stop) in [(MANAGED, 1, 1), ("managed = [\"shared\"]\n", 0, 0)] {
        let output = lint_two_findings(managed, status);
        let mut numbers = numbers_of_the_last_line(&output);
        numbers.sort_unstable();
        assert_eq!(numbers, [stop, 2], "{}", output.text());
    }
}

// behavior-alpha-14-structure: SIGHUP during structure lint removes the planted cases
#[test]
fn sighup_leaves_no_planted_file() {
    stop_lint_with("-HUP");
}
