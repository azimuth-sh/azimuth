//! The behaviors of step 17 of docs/increments/alpha-14-structure.md on a reference that reaches
//! into another area: what it reaches, what the core rule and the rules of the form `reference`
//! make of it, and how `structure facts` shows it. The builder is `test-graph-builder`, which prints
//! the document a test wrote.
//!
//! Such a reference stands in the document of the area that holds its `from` unit, with `to_file`
//! and `to_line` in place of `to`. A test that expects no finding about it also holds something
//! that the same run reports, so it cannot pass because nothing ran.

use azimuth_tests::*;

const MANAGED: &str = "managed = [\".\"]\n";

const UNREACHED_ID: &str = "code-is-reached-or-loaded";
const CORE_ID: &str = "only-tests-apparatus-and-global-units-reference-an-operation";

/// Each kind with its folder and its role.
const KINDS: [(&str, &str, &str); 6] = [
    ("slice", "desk", "operation"),
    ("shared", "shared", "shared"),
    ("policy", "policy", "private"),
    ("start-up", "root", "global"),
    ("test", "tests", "test"),
    ("harness", "harness", "apparatus"),
];

// The graph

fn kind_of(spec: &str) -> (&'static str, &'static str, &'static str, &str) {
    let (kind, name) = spec.split_once(':').unwrap_or_else(|| panic!("`{spec}` is not kind:Name"));
    let (kind, folder, role) = KINDS.into_iter().find(|(known, ..)| *known == kind).unwrap_or_else(|| panic!("no kind `{kind}`"));
    (kind, folder, role, name)
}

/// The file of a unit, given as `kind:Name`, under the folder of its area.
fn file_in(area: &str, spec: &str) -> String {
    let (_, folder, _, name) = kind_of(spec);
    format!("{area}/{folder}/{name}.txt")
}

fn name_of(spec: &str) -> &str {
    kind_of(spec).3
}

fn lines(file: &str, first_line: u64, last_line: u64) -> serde_json::Value {
    json!({ "file": file, "first_line": first_line, "last_line": last_line })
}

fn unit_with(spec: &str, files: &[serde_json::Value]) -> serde_json::Value {
    let (kind, _, role, name) = kind_of(spec);
    json!({ "name": name, "kind": kind, "role": role, "files": files })
}

/// A unit in its own file, on the lines 5 to 9.
fn unit_in(area: &str, spec: &str) -> serde_json::Value {
    unit_with(spec, &[lines(&file_in(area, spec), 5, 9)])
}

fn units_in(area: &str, specs: &[&str]) -> Vec<serde_json::Value> {
    specs.iter().map(|spec| unit_in(area, spec)).collect()
}

fn reference_in(area: &str, from: &str, to: &str) -> serde_json::Value {
    json!({ "from": name_of(from), "to": name_of(to), "member": "Run", "file": file_in(area, from), "line": 6 })
}

/// A reference of a unit of `area` into another area: the place where the used code is declared,
/// and no `to`.
fn reference_into(area: &str, from: &str, to_file: &str, to_line: u64) -> serde_json::Value {
    json!({ "from": name_of(from), "to_file": to_file, "to_line": to_line, "member": "Run", "file": file_in(area, from), "line": 7 })
}

/// A test of the area that references each of these units of it, so that all of them are reached.
fn reached_by_a_test(area: &str, specs: &[&str]) -> serde_json::Value {
    let mut units = units_in(area, specs);
    units.push(unit_in(area, "test:AllTests"));
    let references: Vec<_> = specs.iter().map(|spec| reference_in(area, "test:AllTests", spec)).collect();
    json!({ "units": units, "references": references })
}

fn with_references(mut lists: serde_json::Value, further: &[serde_json::Value]) -> serde_json::Value {
    lists["references"].as_array_mut().expect("the references").extend_from_slice(further);
    graph_document(lists)
}

// The repositories

fn kinds() -> String {
    KINDS
        .iter()
        .map(|(kind, folder, role)| {
            format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"**/{folder}/{{Name}}.txt\" }}\nunit_name = \"{{Name}}\"\n")
        })
        .collect()
}

/// The components `api` and `website`, each with its managed area of the same name. `website_rules`
/// holds the rules of the profile of `website`.
fn payouts(api: &serde_json::Value, website: &serde_json::Value, website_rules: &str) -> Repo {
    let repo = Repo::two_areas_with_graphs(api, website);
    for (area, rules) in [("api", ""), ("website", website_rules)] {
        let graph = repo.beside(&format!("{area}.json"));
        let builder = graph_builder_table(&format!("--document {}", graph.display()));
        repo.write(&format!("azimuth/structure/{area}.toml"), &format!("{MANAGED}\n{builder}\n{}{rules}", kinds()));
    }
    repo.commit_all("the profiles of the two areas");
    repo
}

/// Lists both areas in one component, as where two programs of it share code.
fn one_component(repo: &Repo) {
    repo.replace(PROJECT_FILE, "\n[[component]]\nname = \"website\"\nareas = [\"website\"]\n", "");
    repo.replace(PROJECT_FILE, "areas = [\"api\"]", "areas = [\"api\", \"website\"]");
    repo.commit_all("one component with both areas");
}

// The findings

/// Each finding of `azimuth structure lint --json` as its rule, file and line, in order.
fn findings(repo: &Repo, status: i32) -> Vec<(String, String, Option<u64>)> {
    let output = repo.azimuth(&["structure", "lint", "--json"]);
    output.expect_status(status);
    let document = output.json();
    assert_eq!(document["format"], "structure-lint-1", "{document:#}");
    let mut found: Vec<_> = document["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("no findings list: {document:#}"))
        .iter()
        .map(|finding| {
            let text = |key: &str| finding[key].as_str().unwrap_or_else(|| panic!("no `{key}`: {finding:#}")).to_string();
            (text("rule"), text("file"), finding["line"].as_u64())
        })
        .collect();
    found.sort();
    found
}

fn finding(rule: &str, file: &str, line: Option<u64>) -> (String, String, Option<u64>) {
    (rule.to_string(), file.to_string(), line)
}

fn sorted(mut findings: Vec<(String, String, Option<u64>)>) -> Vec<(String, String, Option<u64>)> {
    findings.sort();
    findings
}

/// The findings about these units of the area, which nothing reaches.
fn unreached(area: &str, specs: &[&str]) -> Vec<(String, String, Option<u64>)> {
    specs.iter().map(|spec| finding(UNREACHED_ID, &file_in(area, spec), None)).collect()
}

// What a reference into another area reaches

// behavior-alpha-14-structure: A unit that only a reference from a reached unit of another area reaches gives no unreached finding
#[test]
fn a_reference_from_a_reached_unit_of_another_area_reaches() {
    let api = graph_document(json!({
        "units": units_in("api", &["shared:Schedule", "shared:Money", "shared:Rounding"]),
        "references": [reference_in("api", "shared:Schedule", "shared:Money")],
    }));
    let website = with_references(
        {
            let mut lists = reached_by_a_test("website", &["shared:Caller"]);
            lists["units"].as_array_mut().unwrap().push(unit_in("website", "shared:Orphan"));
            lists
        },
        &[
            reference_into("website", "shared:Caller", &file_in("api", "shared:Schedule"), 6),
            reference_into("website", "shared:Orphan", &file_in("api", "shared:Rounding"), 6),
        ],
    );
    let repo = payouts(&api, &website, "");
    // One component holds both areas, as where two programs of it share a library.
    repo.replace(PROJECT_FILE, "\n[[component]]\nname = \"website\"\nareas = [\"website\"]\n", "");
    repo.replace(PROJECT_FILE, "areas = [\"api\"]", "areas = [\"api\", \"website\"]");
    repo.commit_all("one component with both areas");

    let mut expected = unreached("api", &["shared:Rounding"]);
    expected.extend(unreached("website", &["shared:Orphan"]));
    assert_eq!(findings(&repo, 1), sorted(expected));
}

// behavior-alpha-14-structure: A reference into another area reaches a unit there whose area belongs to another component
#[test]
fn a_reference_reaches_into_the_area_of_another_component() {
    let api = graph_document(json!({ "units": units_in("api", &["shared:Schedule", "shared:Orphan"]) }));
    let website = with_references(
        reached_by_a_test("website", &["shared:Caller"]),
        &[reference_into("website", "shared:Caller", &file_in("api", "shared:Schedule"), 6)],
    );
    let mut expected = unreached("api", &["shared:Orphan"]);
    expected.push(finding("code-references-only-its-own-component-and-libraries", "website/shared/Caller.txt", Some(7)));
    assert_eq!(findings(&payouts(&api, &website, ""), 1), sorted(expected));
}

// behavior-alpha-14-structure: A reference into another area whose `to_line` two units of that area hold reaches both
#[test]
fn a_line_that_two_units_hold_reaches_both() {
    let file = "api/shared/Money.txt";
    let api = graph_document(json!({ "units": [
        unit_with("shared:Money", &[lines(file, 1, 20)]),
        unit_with("shared:Schedule", &[lines(file, 5, 9)]),
        unit_with("shared:Orphan", &[lines(file, 12, 15)]),
    ] }));
    // The first and the last line of the inner unit are lines of it.
    for to_line in [5, 7, 9] {
        let website = with_references(
            reached_by_a_test("website", &["shared:Caller"]),
            &[reference_into("website", "shared:Caller", file, to_line)],
        );
        let repo = payouts(&api, &website, "");
        one_component(&repo);
        assert_eq!(findings(&repo, 1), vec![finding(UNREACHED_ID, file, None)], "to_line {to_line}");
        // The three units share the file, so only the message tells which one the finding is about.
        let output = repo.azimuth(&["structure", "lint"]);
        output.expect_status(1);
        assert!(output.stdout.contains("`Orphan`"), "to_line {to_line}: {}", output.text());
        for reached in ["`Money`", "`Schedule`"] {
            assert!(!output.stdout.contains(reached), "to_line {to_line}: {}", output.text());
        }
    }
}

// behavior-alpha-14-structure: A unit of another area is reported as unreached code when the `to_line` of the only reference into it lies outside its lines
#[test]
fn a_line_outside_the_lines_of_a_unit_does_not_reach_it() {
    let below = "api/shared/Below.txt";
    let above = "api/shared/Above.txt";
    let split = "api/shared/Split.txt";
    let api = graph_document(json!({ "units": [
        unit_in("api", "shared:Reached"),
        unit_in("api", "shared:Below"),
        unit_in("api", "shared:Above"),
        // The line 3 is a line of the other file of `Split`, not of the file that is referenced.
        unit_with("shared:Split", &[lines(split, 5, 9), lines("api/shared/SplitMore.txt", 1, 9)]),
    ] }));
    let website = with_references(
        reached_by_a_test("website", &["shared:Caller"]),
        &[
            reference_into("website", "shared:Caller", &file_in("api", "shared:Reached"), 6),
            reference_into("website", "shared:Caller", below, 4),
            reference_into("website", "shared:Caller", above, 10),
            reference_into("website", "shared:Caller", split, 3),
        ],
    );
    let expected = unreached("api", &["shared:Below", "shared:Above", "shared:Split"]);
    let repo = payouts(&api, &website, "");
    one_component(&repo);
    assert_eq!(findings(&repo, 1), sorted(expected));
}

// behavior-alpha-14-structure: A reference into a file of an area that no structure profile reads gives no finding
#[test]
fn a_reference_into_an_area_with_no_profile_is_no_finding() {
    let helper = "scripts/shared/Helper.txt";
    let api = graph_document(json!({}));
    let mut lists = reached_by_a_test("website", &["slice:Pay"]);
    lists["units"].as_array_mut().unwrap().push(unit_in("website", "shared:Orphan"));
    let website = with_references(lists, &[reference_into("website", "slice:Pay", helper, 6)]);
    let repo = payouts(&api, &website, "");
    repo.append(
        PROJECT_FILE,
        "\n[[area]]\nname = \"scripts\"\nrepository = \"payouts\"\n\n[[component]]\nname = \"scripts\"\nareas = [\"scripts\"]\n",
    );
    repo.append(REPOSITORY_FILE, "\n[[area]]\nname = \"scripts\"\nmounts = [\"scripts\"]\n");
    repo.write(helper, "a helper\n");
    repo.commit_all("an area that no structure profile reads");

    assert_eq!(findings(&repo, 1), unreached("website", &["shared:Orphan"]));
    let output = repo.azimuth(&["structure", "lint"]);
    output.expect_status(1);
    assert!(!output.text().contains(helper), "{}", output.text());
}

// The rules

// behavior-alpha-14-structure: The core rule reports a unit that references an operation of another area
#[test]
fn the_core_rule_reads_a_reference_into_another_area() {
    let approve = file_in("api", "slice:Approve");
    let money = file_in("api", "shared:Money");
    let api = graph_document(reached_by_a_test("api", &["slice:Approve", "shared:Money"]));
    let may_not = ["slice:Pay", "policy:Limit", "shared:Jobs"];
    let may = ["test:PayTests", "harness:Seed", "start-up:Program"];
    let mut callers: Vec<&str> = may_not.to_vec();
    callers.extend(["harness:Seed", "start-up:Program", "shared:Reader"]);
    let mut lists = reached_by_a_test("website", &callers);
    lists["units"].as_array_mut().unwrap().push(unit_in("website", "test:PayTests"));
    let mut references: Vec<_> = may_not.iter().chain(&may).map(|from| reference_into("website", from, &approve, 6)).collect();
    // Shared code of another area may be referenced.
    references.push(reference_into("website", "shared:Reader", &money, 6));
    let website = with_references(lists, &references);
    let repo = payouts(&api, &website, "");
    one_component(&repo);

    let expected = may_not.iter().map(|from| finding(CORE_ID, &file_in("website", from), Some(7))).collect();
    assert_eq!(findings(&repo, 1), sorted(expected));
}

/// A rule that only warns, so it needs no planted case.
fn reference_rule(id: &str, verdict: &str) -> String {
    format!("\n[[rule]]\nid = \"{id}\"\nlevel = \"warn\"\nsays = \"No such reference.\"\n{verdict}\n")
}

// behavior-alpha-14-structure: A rule of the form `reference` does not report a reference into another area
#[test]
fn a_reference_rule_reads_only_its_own_area() {
    const FORBIDDEN: &str = "no-slice-uses-shared-code";
    const BY_PATH: &str = "no-desk-file-uses-a-shared-file";
    const ALLOWED: &str = "slices-use-only-policies";
    let rules = [
        reference_rule(FORBIDDEN, "forbidden = { reference = { from = { kind = \"slice\" }, to = { kind = \"shared\" } } }"),
        reference_rule(BY_PATH, "forbidden = { reference = { from = { path = \"**/desk/**\" }, to = { path = \"**/shared/**\" } } }"),
        reference_rule(ALLOWED, "allowed = { reference = { from = { kind = \"slice\" }, to = { kind = \"policy\" } } }"),
    ]
    .concat();
    let api = graph_document(reached_by_a_test("api", &["shared:Money"]));
    let website = with_references(
        reached_by_a_test("website", &["slice:Local", "slice:Across", "shared:Format"]),
        &[
            reference_in("website", "slice:Local", "shared:Format"),
            reference_into("website", "slice:Across", &file_in("api", "shared:Money"), 6),
        ],
    );
    let local = file_in("website", "slice:Local");
    let expected = [FORBIDDEN, BY_PATH, ALLOWED].iter().map(|rule| finding(rule, &local, Some(6))).collect();
    let repo = payouts(&api, &website, &rules);
    one_component(&repo);
    assert_eq!(findings(&repo, 0), sorted(expected));
}

// The facts

// behavior-alpha-14-structure: `azimuth structure facts --json` shows `to_file` and `to_line` of a reference into another area
#[test]
fn facts_json_shows_the_place_of_a_reference_into_another_area() {
    let money = file_in("api", "shared:Money");
    let api = graph_document(json!({ "units": units_in("api", &["shared:Money"]) }));
    let across = reference_into("website", "slice:Pay", &money, 6);
    let within = reference_in("website", "slice:Pay", "shared:Format");
    let website = graph_document(json!({
        "units": units_in("website", &["slice:Pay", "shared:Format"]),
        "references": [across, within],
    }));
    let repo = payouts(&api, &website, "");

    let output = repo.azimuth(&["structure", "facts", "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["format"], "structure-facts-1", "{document:#}");
    assert_no_null(&document, "structure facts");
    let printed = document["references"].as_array().unwrap_or_else(|| panic!("no `references`: {document:#}"));
    assert_eq!(printed.len(), 2, "{document:#}");
    for reference in [across, within] {
        let mut expected = reference;
        expected["area"] = json!("website");
        assert!(printed.contains(&expected), "no {expected:#} in {document:#}");
    }
}

// Implementations and type arguments across areas

/// An implementation in a unit of `area` of an interface that another area declares: the place of
/// the interface, and no `interface`.
fn implementation_of_another_area(area: &str, unit: &str, interface_file: &str, interface_line: u64, member: &str) -> serde_json::Value {
    json!({ "unit": name_of(unit), "interface_file": interface_file, "interface_line": interface_line,
        "interface_type": "Payouts.IPayoutRule", "members": [member], "file": file_in(area, unit), "line": 6 })
}

// behavior-alpha-14-structure: A call through an interface member reaches an implementation whose `interface_file` and `interface_line` lie in another area
#[test]
fn a_call_reaches_an_implementation_in_another_area() {
    let rule = file_in("api", "shared:IRule");
    let mut lists = reached_by_a_test("api", &["shared:Evaluator"]);
    lists["units"].as_array_mut().unwrap().push(unit_in("api", "shared:IRule"));
    let api = with_references(lists, &[reference_in("api", "shared:Evaluator", "shared:IRule")]);
    let website = graph_document(json!({
        "units": units_in("website", &["policy:Cutoff", "policy:Described", "policy:Outside"]),
        "implementations": [
            implementation_of_another_area("website", "policy:Cutoff", &rule, 6, "Run"),
            // No call names this member.
            implementation_of_another_area("website", "policy:Described", &rule, 6, "Describe"),
            // No unit of `api` holds this line.
            implementation_of_another_area("website", "policy:Outside", &rule, 12, "Run"),
        ],
    }));
    let expected = unreached("website", &["policy:Described", "policy:Outside"]);
    assert_eq!(findings(&payouts(&api, &website, ""), 1), sorted(expected));
}

// behavior-alpha-14-structure: An implementation of an interface of another area that a reached call of that interface reaches is not reported as unreached code
#[test]
fn an_implementation_that_a_reached_call_reaches_is_no_unreached_code() {
    let api = graph_document(json!({ "units": units_in("api", &["shared:IRule", "shared:IIdle"]) }));
    let mut lists = reached_by_a_test("website", &["shared:Evaluator"]);
    lists["units"]
        .as_array_mut()
        .unwrap()
        .extend(units_in("website", &["shared:Idle", "policy:Cutoff", "policy:Sleeper"]));
    lists["implementations"] = json!([
        implementation_of_another_area("website", "policy:Cutoff", &file_in("api", "shared:IRule"), 6, "Run"),
        implementation_of_another_area("website", "policy:Sleeper", &file_in("api", "shared:IIdle"), 6, "Run"),
    ]);
    let website = with_references(
        lists,
        &[
            reference_into("website", "shared:Evaluator", &file_in("api", "shared:IRule"), 6),
            // Nothing reaches the caller, so its call reaches nothing.
            reference_into("website", "shared:Idle", &file_in("api", "shared:IIdle"), 6),
        ],
    );
    let mut expected = unreached("api", &["shared:IIdle"]);
    expected.extend(unreached("website", &["shared:Idle", "policy:Sleeper"]));
    let repo = payouts(&api, &website, "");
    one_component(&repo);
    assert_eq!(findings(&repo, 1), sorted(expected));
}

/// The kind of the units that are reached through the type argument of their interface.
const HANDLER_KIND: &str = "\n[[kind]]\nname = \"handler\"\nrole = \"operation\"\nmatch = { path = \"**/handlers/{Name}.txt\" }\nunit_name = \"{Name}\"\nreached_with = \"T\"\n";

// behavior-alpha-14-structure: A unit is reached through a `reached_with` type argument of another area that is written as a file and a line
#[test]
fn a_unit_is_reached_through_a_type_argument_of_another_area() {
    let handler_file = |name: &str| format!("website/handlers/{name}.txt");
    let handler = |name: &str, file: &str, line: u64| {
        json!({ "name": name, "kind": "handler", "role": "operation", "reached_with": [{ "file": file, "line": line }],
            "files": [lines(&handler_file(name), 5, 9)] })
    };
    let made = file_in("api", "shared:LoanMade");
    let mut api = reached_by_a_test("api", &["shared:LoanMade"]);
    api["units"].as_array_mut().unwrap().push(unit_in("api", "shared:Unused"));
    let website = graph_document(json!({ "units": [
        handler("Notify", &made, 6),
        // Nothing reaches the type argument.
        handler("Stale", &file_in("api", "shared:Unused"), 6),
        // No unit of `api` holds this line.
        handler("Missed", &made, 12),
    ] }));
    let repo = payouts(&graph_document(api), &website, HANDLER_KIND);

    let mut expected = unreached("api", &["shared:Unused"]);
    expected.extend(["Missed", "Stale"].map(|name| finding(UNREACHED_ID, &handler_file(name), None)));
    assert_eq!(findings(&repo, 1), sorted(expected));
}

// behavior-alpha-14-structure: `azimuth structure facts --json` shows `interface_file` and `interface_line` of an implementation of an interface in another area
#[test]
fn facts_json_shows_the_place_of_an_interface_of_another_area() {
    let api = graph_document(json!({ "units": units_in("api", &["shared:IRule"]) }));
    let across = implementation_of_another_area("website", "policy:Cutoff", &file_in("api", "shared:IRule"), 6, "Run");
    let within = json!({ "unit": "Local", "interface": "Contract", "interface_type": "Payouts.IContract",
        "members": ["Run"], "file": file_in("website", "policy:Local"), "line": 6 });
    let website = graph_document(json!({
        "units": units_in("website", &["policy:Cutoff", "policy:Local", "shared:Contract"]),
        "implementations": [across, within],
    }));
    let repo = payouts(&api, &website, "");

    let output = repo.azimuth(&["structure", "facts", "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["format"], "structure-facts-1", "{document:#}");
    assert_no_null(&document, "structure facts");
    let printed = document["implementations"].as_array().unwrap_or_else(|| panic!("no `implementations`: {document:#}"));
    assert_eq!(printed.len(), 2, "{document:#}");
    for implementation in [across, within] {
        let mut expected = implementation;
        expected["area"] = json!("website");
        assert!(printed.contains(&expected), "no {expected:#} in {document:#}");
    }
}
