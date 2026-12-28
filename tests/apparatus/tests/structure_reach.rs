//! The behaviors of step 17 of docs/increments/alpha-14-structure.md on the core rules that
//! `azimuth structure lint` holds about files, reach and markers: mixed files, unclaimed files,
//! unreached code and apparatus, and marked tests. The builder is `test-graph-builder`, which
//! prints the document a test wrote.
//!
//! No test unit is added to a document by itself: each test names what reaches what. A test that
//! expects no finding about a unit also holds a unit that the same rule reports, so it cannot pass
//! because the rule did not run.

use azimuth_tests::*;

const MANAGED: &str = "managed = [\".\"]\n";

const MIXED: &str = "A file holds no units of a code role together with units of the role test or apparatus.";
const UNCLAIMED: &str = "A kind claims every file that the graph builder reads in a managed folder.";
const UNREACHED: &str = "Unreached code is a finding.";
const UNREACHED_APPARATUS: &str = "Apparatus that nothing reaches and no suite loads is a finding.";
const MARKER: &str = "A marked test stands in a unit of the role test.";

/// Each kind with its folder, its role and its further lines.
const KINDS: [(&str, &str, &str, &str); 11] = [
    ("slice", "desk", "operation", ""),
    ("endpoint", "endpoints", "operation", "discovered_through = \"Desk.IEndpoint\"\n"),
    ("handler", "handlers", "operation", "reached_with = \"T\"\n"),
    ("setup", "setup", "setup", ""),
    ("shared", "shared", "shared", ""),
    ("entity", "entity", "shared", ""),
    ("policy", "policy", "private", ""),
    ("start-up", "root", "global", ""),
    ("loose", "other", "other", ""),
    ("test", "tests", "test", ""),
    ("harness", "harness", "apparatus", ""),
];

// The graph

fn kind_of(spec: &str) -> (&'static str, &'static str, &'static str, &str) {
    let (kind, name) = spec.split_once(':').unwrap_or_else(|| panic!("`{spec}` is not kind:Name"));
    let (kind, folder, role, _) = KINDS.iter().find(|known| known.0 == kind).unwrap_or_else(|| panic!("no kind {kind}"));
    (kind, folder, role, name)
}

/// The file of a unit, given as `kind:Name`.
fn file_of(spec: &str) -> String {
    let (_, folder, _, name) = kind_of(spec);
    format!("{folder}/{name}.txt")
}

fn name_of(spec: &str) -> &str {
    kind_of(spec).3
}

fn unit_at(spec: &str, file: &str, first_line: u64, last_line: u64) -> serde_json::Value {
    let (kind, _, role, name) = kind_of(spec);
    json!({ "name": name, "kind": kind, "role": role,
        "files": [{ "file": file, "first_line": first_line, "last_line": last_line }] })
}

fn unit(spec: &str) -> serde_json::Value {
    unit_at(spec, &file_of(spec), 1, 9)
}

fn units(specs: &[&str]) -> Vec<serde_json::Value> {
    specs.iter().map(|spec| unit(spec)).collect()
}

/// A reference that names a type and calls no member.
fn names(from: &str, to: &str) -> serde_json::Value {
    json!({ "from": name_of(from), "to": name_of(to), "file": file_of(from), "line": 3 })
}

fn calls(from: &str, to: &str, member: &str) -> serde_json::Value {
    let mut reference = names(from, to);
    reference["member"] = json!(member);
    reference
}

fn references(pairs: &[(&str, &str)]) -> Vec<serde_json::Value> {
    pairs.iter().map(|(from, to)| calls(from, to, "Run")).collect()
}

fn implementation(unit: &str, interface: &str, interface_type: &str, members: &[&str]) -> serde_json::Value {
    json!({ "unit": name_of(unit), "interface": name_of(interface), "interface_type": interface_type,
        "members": members, "file": file_of(unit), "line": 2 })
}

fn graph(units: &[serde_json::Value], references: &[serde_json::Value], further: serde_json::Value) -> serde_json::Value {
    let mut lists = json!({ "units": units, "references": references });
    for (name, list) in further.as_object().expect("the further lists") {
        lists[name] = list.clone();
    }
    graph_document(lists)
}

fn graph_of(specs: &[&str], pairs: &[(&str, &str)]) -> serde_json::Value {
    graph(&units(specs), &references(pairs), json!({}))
}

// The repository

fn kinds() -> String {
    KINDS
        .iter()
        .map(|(kind, folder, role, lines)| {
            format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"{folder}/{{Name}}.txt\" }}\nunit_name = \"{{Name}}\"\n{lines}")
        })
        .collect()
}

/// The desk whose builder prints the document. `top` holds the keys of the top level of the profile.
fn desk_with(top: &str, files: &[(&str, &str)], document: &serde_json::Value) -> Repo {
    let profile = format!("{top}\n[builder]\ncommand = \"test-graph-builder --document ../graph.json\"\n{}", kinds());
    let repo = Repo::desk_with_profile(&profile, files);
    repo.write_graph("graph.json", document);
    repo
}

fn desk(document: &serde_json::Value) -> Repo {
    desk_with(MANAGED, &[], document)
}

/// The desk whose suite loads these entries, with each of `files` in the tree.
fn desk_that_loads(entries: &[&str], files: &[&str], document: &serde_json::Value) -> Repo {
    let written: Vec<(&str, &str)> = files.iter().map(|file| (*file, "loaded by the runner\n")).collect();
    let repo = desk_with(MANAGED, &written, document);
    repo.replace(PROJECT_FILE, "needs = []", &format!("needs = []\nloads = {}", json!(entries)));
    repo.commit_all("the files the suite loads");
    repo
}

// The findings

fn lint(repo: &Repo, status: i32) -> Output {
    let output = repo.azimuth(&["structure", "lint"]);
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

/// The findings with these words are at the units of `at`, and at none of `not_at`.
fn finds(output: &Output, word: &str, at: &[&str], not_at: &[&str]) {
    for spec in at {
        reported(output, &file_of(spec), word);
    }
    for spec in not_at {
        not_reported(output, &file_of(spec), word);
    }
}

fn lint_json(repo: &Repo, status: i32) -> Vec<serde_json::Value> {
    let output = repo.azimuth(&["structure", "lint", "--json"]);
    output.expect_status(status);
    let document = output.json();
    assert_eq!(document["format"], "structure-lint-1", "{document:#}");
    document["findings"].as_array().cloned().unwrap_or_else(|| panic!("no findings list: {document:#}"))
}

/// The one finding with this `rule` stands at the file.
fn one_finding_of(findings: &[serde_json::Value], rule: &str, file: &str) {
    let found: Vec<&serde_json::Value> = findings.iter().filter(|finding| finding["rule"] == rule).collect();
    assert_eq!(found.len(), 1, "not one finding of the rule `{rule}`: {findings:#?}");
    assert_eq!(found[0]["file"], file, "{findings:#?}");
}

// Files that hold code and tests

// behavior-alpha-14-structure: `azimuth structure lint` reports a file that holds a unit of a code role and a unit of the role test or apparatus
#[test]
fn a_file_with_code_and_tests_is_reported() {
    let code_roles = ["slice:Lend", "setup:Setup", "shared:Money", "policy:Limit", "start-up:Program"];
    for code in code_roles {
        for other in ["test:MixedTests", "harness:Seed"] {
            let mixed = "desk/Mixed.txt";
            let document = graph(&[unit_at(code, mixed, 1, 4), unit_at(other, mixed, 5, 9)], &[], json!({}));
            let output = lint(&desk(&document), 1);
            reported(&output, mixed, MIXED);
        }
    }
    let document = graph(
        &[
            unit_at("shared:A", "shared/Two.txt", 1, 4),
            unit_at("policy:B", "shared/Two.txt", 5, 9),
            unit_at("test:ATests", "tests/Two.txt", 1, 4),
            unit_at("harness:C", "tests/Two.txt", 5, 9),
            unit_at("shared:D", "shared/Mixed.txt", 1, 4),
            unit_at("test:DTests", "shared/Mixed.txt", 5, 9),
        ],
        &[],
        json!({}),
    );
    let output = lint(&desk(&document), 1);
    reported(&output, "shared/Mixed.txt", MIXED);
    not_reported(&output, "shared/Two.txt", MIXED);
    not_reported(&output, "tests/Two.txt", MIXED);
}

// behavior-alpha-14-structure: The finding for a file that holds code and tests has `rule` `code-and-tests-stand-in-separate-files`
#[test]
fn the_finding_about_a_mixed_file_has_its_id() {
    let document = graph(
        &[unit_at("shared:Money", "shared/Mixed.txt", 1, 4), unit_at("test:MoneyTests", "shared/Mixed.txt", 5, 9)],
        &[calls("test:MoneyTests", "shared:Money", "Run")],
        json!({}),
    );
    one_finding_of(&lint_json(&desk(&document), 1), "code-and-tests-stand-in-separate-files", "shared/Mixed.txt");
}

// Files that no kind claims

fn graph_with_unclaimed(files: &[&str]) -> serde_json::Value {
    graph(&[], &[], json!({ "unclaimed": files }))
}

// behavior-alpha-14-structure: It reports a file in a managed folder that no kind claims
// behavior-alpha-14-structure: The files it reports as claimed by no kind are the files that the builder names
// behavior-alpha-14-structure: A file in a managed folder that the builder does not read gives no finding
#[test]
fn the_unclaimed_files_that_the_builder_names_are_reported() {
    let repo = desk_with(
        "managed = [\"desk\"]\n",
        &[("desk/Retry.dat", "retry\n"), ("desk/deep/Trace.dat", "trace\n"), ("desk/README.md", "the desk\n")],
        &graph_with_unclaimed(&["desk/Retry.dat", "desk/deep/Trace.dat"]),
    );
    let findings = lint_json(&repo, 1);
    let mut files: Vec<&str> = findings
        .iter()
        .filter(|finding| finding["rule"] == "a-kind-claims-every-file")
        .map(|finding| finding["file"].as_str().expect("the file of a finding"))
        .collect();
    files.sort_unstable();
    assert_eq!(files, ["desk/Retry.dat", "desk/deep/Trace.dat"], "{findings:#?}");

    let output = lint(&repo, 1);
    reported(&output, "desk/Retry.dat", UNCLAIMED);
    assert!(!output.stdout.contains("desk/README.md"), "{}", output.text());
}

// behavior-alpha-14-structure: A file outside the managed folders that no kind claims gives no finding
#[test]
fn an_unclaimed_file_outside_the_managed_folders_is_no_finding() {
    let repo = desk_with("managed = [\"desk\"]\n", &[], &graph_with_unclaimed(&["desk/Stray.dat", "shared/Stray.dat"]));
    let output = lint(&repo, 1);
    reported(&output, "desk/Stray.dat", UNCLAIMED);
    assert!(!output.stdout.contains("shared/Stray.dat"), "{}", output.text());
}

// behavior-alpha-14-structure: The finding for a file that no kind claims has `rule` `a-kind-claims-every-file`
#[test]
fn the_finding_about_an_unclaimed_file_has_its_id() {
    let findings = lint_json(&desk(&graph_with_unclaimed(&["desk/Stray.dat"])), 1);
    one_finding_of(&findings, "a-kind-claims-every-file", "desk/Stray.dat");
}

// Unreached code

// behavior-alpha-14-structure: It reports a unit of the role operation in a managed folder that no link or reference reaches and no suite loads
// behavior-alpha-14-structure: It reports such a unit of the role private
// behavior-alpha-14-structure: It reports such a unit of the role shared
#[test]
fn a_unit_that_nothing_reaches_is_reported() {
    let specs = ["slice:Orphan", "policy:Orphan2", "shared:Orphan3", "slice:Lend"];
    let output = lint(&desk(&graph_of(&[&specs[..], &["test:LendTests"]].concat(), &[("test:LendTests", "slice:Lend")])), 1);
    finds(&output, UNREACHED, &specs[..3], &["slice:Lend"]);
}

// behavior-alpha-14-structure: A unit that a reference from a reached unit reaches gives no such finding
#[test]
fn a_reference_from_a_reached_unit_reaches() {
    let document = graph_of(
        &["test:LendTests", "slice:Lend", "shared:Money", "policy:Limit", "shared:Orphan"],
        &[("test:LendTests", "slice:Lend"), ("slice:Lend", "shared:Money"), ("shared:Money", "policy:Limit")],
    );
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED, &["shared:Orphan"], &["slice:Lend", "shared:Money", "policy:Limit"]);
}

// behavior-alpha-14-structure: Units that reference only each other are each reported as unreached code
#[test]
fn units_that_reference_only_each_other_are_unreached() {
    let document = graph_of(&["shared:Job", "policy:Format"], &[("shared:Job", "policy:Format"), ("policy:Format", "shared:Job")]);
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED, &["shared:Job", "policy:Format"], &[]);
}

// behavior-alpha-14-structure: A unit that only an unreached unit references is reported as unreached code
#[test]
fn a_reference_from_an_unreached_unit_reaches_nothing() {
    let document = graph_of(&["slice:Orphan", "shared:Money"], &[("slice:Orphan", "shared:Money")]);
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED, &["slice:Orphan", "shared:Money"], &[]);
}

/// Nothing references `from`, which alone references `shared:Money`.
fn reaches_from(from: &str) {
    let document = graph_of(&[from, "shared:Money", "shared:Orphan"], &[(from, "shared:Money")]);
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED, &["shared:Orphan"], &["shared:Money", from]);
}

// behavior-alpha-14-structure: A unit that only a test references gives no unreached finding
#[test]
fn a_test_is_where_reach_starts() {
    reaches_from("test:MoneyTests");
}

// behavior-alpha-14-structure: A unit that only a global unit references gives no unreached finding
#[test]
fn a_global_unit_is_where_reach_starts() {
    reaches_from("start-up:Program");
}

// behavior-alpha-14-structure: A unit that only a unit of the role setup references gives no unreached finding, also when nothing references the setup unit
#[test]
fn a_setup_unit_is_where_reach_starts() {
    reaches_from("setup:LoansSetup");
}

// behavior-alpha-14-structure: A unit that only a unit of a file that a suite loads references gives no unreached finding
// behavior-alpha-14-structure: A unit whose file a suite names under `loads` gives no such finding
#[test]
fn a_loaded_file_is_where_reach_starts() {
    let document = graph_of(
        &["shared:Boot", "shared:Money", "slice:Loaded", "shared:Orphan"],
        &[("shared:Boot", "shared:Money")],
    );
    let repo = desk_that_loads(
        &["shared/Boot.txt", "desk/Loaded.txt"],
        &["shared/Boot.txt", "desk/Loaded.txt"],
        &document,
    );
    let output = lint(&repo, 1);
    finds(&output, UNREACHED, &["shared:Orphan"], &["shared:Boot", "shared:Money", "slice:Loaded"]);
}

// behavior-alpha-14-structure: A `loads` entry that is a pattern, such as `website/tests/stand-ins/**`, names every file it matches
#[test]
fn a_loads_pattern_names_every_file_it_matches() {
    let files = ["shared/stand-ins/Bank.txt", "shared/stand-ins/mail/Mail.txt"];
    let document = graph(
        &[unit_at("shared:Bank", files[0], 1, 9), unit_at("shared:Mail", files[1], 1, 9), unit("shared:Orphan")],
        &[],
        json!({}),
    );
    let output = lint(&desk_that_loads(&["shared/stand-ins/**"], &files, &document), 1);
    reported(&output, &file_of("shared:Orphan"), UNREACHED);
    for file in files {
        not_reported(&output, file, UNREACHED);
    }
}

// behavior-alpha-14-structure: A unit that only a unit that a discovery interface finds references gives no unreached finding
// behavior-alpha-14-structure: A unit of a kind that declares `discovered_through` gives no such finding
#[test]
fn a_discovered_unit_is_where_reach_starts() {
    let document = graph(
        &units(&["endpoint:ListLoans", "shared:IEndpoint", "shared:Money", "shared:Orphan"]),
        &[calls("endpoint:ListLoans", "shared:Money", "Run"), names("endpoint:ListLoans", "shared:IEndpoint")],
        json!({ "implementations": [implementation("endpoint:ListLoans", "shared:IEndpoint", "Desk.IEndpoint", &["Map"])] }),
    );
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED, &["shared:Orphan"], &["endpoint:ListLoans", "shared:Money", "shared:IEndpoint"]);
}

// behavior-alpha-14-structure: A private unit whose only path is a call through a discovery interface is reported as unreached code
#[test]
fn a_call_through_a_discovery_interface_is_not_followed() {
    let document = graph(
        &units(&["start-up:Program", "shared:IEndpoint", "endpoint:ListLoans", "policy:Hidden"]),
        &[calls("start-up:Program", "shared:IEndpoint", "Map")],
        json!({ "implementations": [
            implementation("endpoint:ListLoans", "shared:IEndpoint", "Desk.IEndpoint", &["Map"]),
            implementation("policy:Hidden", "shared:IEndpoint", "Desk.IEndpoint", &["Map"]),
        ] }),
    );
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED, &["policy:Hidden"], &["endpoint:ListLoans", "shared:IEndpoint"]);
}

/// A tested slice uses `shared:IRule` by `uses`, and the private units implement it.
fn rules_behind_an_interface(uses: serde_json::Value, implementations: &[(&str, &str)]) -> serde_json::Value {
    let mut specs = vec!["test:LendTests", "slice:Lend", "shared:IRule"];
    specs.extend(implementations.iter().map(|(unit, _)| *unit));
    let implementations: Vec<serde_json::Value> = implementations
        .iter()
        .map(|(unit, member)| implementation(unit, "shared:IRule", "Desk.IRule", &[member]))
        .collect();
    graph(
        &units(&specs),
        &[calls("test:LendTests", "slice:Lend", "Run"), uses],
        json!({ "implementations": implementations }),
    )
}

// behavior-alpha-14-structure: A private unit that implements a member that a reference with that member names gives no unreached finding, also when no reference names the unit
#[test]
fn a_call_through_an_interface_reaches_its_implementations() {
    let document = rules_behind_an_interface(
        calls("slice:Lend", "shared:IRule", "Check"),
        &[("policy:MaxAmount", "Check"), ("policy:MaxCount", "Check")],
    );
    let mut with_orphan = document.clone();
    with_orphan["units"].as_array_mut().unwrap().push(unit("policy:Orphan"));
    let output = lint(&desk(&with_orphan), 1);
    finds(&output, UNREACHED, &["policy:Orphan"], &["policy:MaxAmount", "policy:MaxCount", "shared:IRule"]);
}

// behavior-alpha-14-structure: A private unit whose interface other units name only as a type is reported as unreached code
#[test]
fn a_reference_that_only_names_an_interface_reaches_nothing() {
    let document = rules_behind_an_interface(names("slice:Lend", "shared:IRule"), &[("policy:MaxAmount", "Check")]);
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED, &["policy:MaxAmount"], &["shared:IRule"]);
}

// behavior-alpha-14-structure: A unit is reported as unreached code when the only calls through its interface name a member that its implementation does not list
#[test]
fn a_call_reaches_only_the_implementations_of_the_called_member() {
    let document = rules_behind_an_interface(
        calls("slice:Lend", "shared:IRule", "Describe"),
        &[("policy:MaxAmount", "Check"), ("policy:Described", "Describe")],
    );
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED, &["policy:MaxAmount"], &["policy:Described"]);
}

/// A handler whose kind declares `reached_with`, with the units of its type argument.
fn handler(spec: &str, reached_with: &[&str]) -> serde_json::Value {
    let mut handler = unit(spec);
    handler["reached_with"] = json!(reached_with);
    handler
}

// behavior-alpha-14-structure: A unit with `reached_with` whose type argument is a unit gives no unreached finding
#[test]
fn a_unit_is_reached_through_its_type_argument() {
    let mut all = units(&["test:LendTests", "entity:LoanMade", "shared:Orphan"]);
    all.push(handler("handler:NotifyReader", &["LoanMade"]));
    let document = graph(&all, &references(&[("test:LendTests", "entity:LoanMade")]), json!({}));
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED, &["shared:Orphan"], &["handler:NotifyReader", "entity:LoanMade"]);
}

// behavior-alpha-14-structure: A unit with `reached_with` whose only path is a call of its interface is reported as unreached code
#[test]
fn an_interface_is_not_followed_to_a_unit_with_reached_with() {
    let mut all = units(&["test:LendTests", "shared:IHandler", "policy:Audit"]);
    all.push(handler("handler:NotifyReader", &[]));
    let document = graph(
        &all,
        &[calls("test:LendTests", "shared:IHandler", "Handle")],
        json!({ "implementations": [
            implementation("handler:NotifyReader", "shared:IHandler", "Desk.IHandler", &["Handle"]),
            implementation("policy:Audit", "shared:IHandler", "Desk.IHandler", &["Handle"]),
        ] }),
    );
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED, &["handler:NotifyReader"], &["policy:Audit", "shared:IHandler"]);
}

// behavior-alpha-14-structure: A test, global or apparatus unit that nothing reaches is not reported as unreached code
#[test]
fn tests_global_units_and_apparatus_are_never_unreached_code() {
    let specs = ["test:LonelyTests", "start-up:Program", "harness:Lonely", "policy:Orphan"];
    let output = lint(&desk(&graph_of(&specs, &[])), 1);
    finds(&output, UNREACHED, &["policy:Orphan"], &specs[..3]);
}

// behavior-alpha-14-structure: An operation that nothing reaches outside the managed folders is not reported as unreached code
#[test]
fn unreached_code_is_found_only_in_managed_folders() {
    let repo = desk_with("managed = [\"shared\"]\n", &[], &graph_of(&["slice:Orphan", "shared:Orphan2"], &[]));
    let output = lint(&repo, 1);
    reported(&output, &file_of("shared:Orphan2"), UNREACHED);
    assert!(lines_about(&output, &file_of("slice:Orphan"), UNREACHED).is_empty(), "{}", output.text());
}

// behavior-alpha-14-structure: An operation that only a registering reference reaches gives no unreached finding
#[test]
fn a_registering_reference_reaches() {
    let mut registering = calls("shared:Router", "slice:Lend", "Run");
    registering["registers"] = json!(true);
    let document = graph(
        &units(&["start-up:Program", "shared:Router", "slice:Lend", "slice:Orphan"]),
        &[calls("start-up:Program", "shared:Router", "Run"), registering],
        json!({}),
    );
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED, &["slice:Orphan"], &["slice:Lend", "shared:Router"]);
}

// behavior-alpha-14-structure: The finding for unreached code has `rule` `code-is-reached-or-loaded`
#[test]
fn the_finding_about_unreached_code_has_its_id() {
    let findings = lint_json(&desk(&graph_of(&["shared:Orphan"], &[])), 1);
    one_finding_of(&findings, "code-is-reached-or-loaded", "shared/Orphan.txt");
}

// Apparatus

// behavior-alpha-14-structure: It reports apparatus that nothing reaches and no suite loads
#[test]
fn apparatus_that_nothing_reaches_is_reported() {
    let document = graph_of(&["harness:Unused", "harness:Used", "test:LendTests"], &[("test:LendTests", "harness:Used")]);
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED_APPARATUS, &["harness:Unused"], &["harness:Used"]);
}

// behavior-alpha-14-structure: Two apparatus units that reference only each other are both reported as unreached apparatus
#[test]
fn apparatus_that_references_only_each_other_is_unreached() {
    let document = graph_of(&["harness:Seed", "harness:Scene"], &[("harness:Seed", "harness:Scene"), ("harness:Scene", "harness:Seed")]);
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED_APPARATUS, &["harness:Seed", "harness:Scene"], &[]);
}

// behavior-alpha-14-structure: Apparatus that a test reaches through other apparatus gives no unreached apparatus finding
#[test]
fn a_test_reaches_apparatus_through_apparatus() {
    let document = graph_of(
        &["test:LendTests", "harness:Seed", "harness:Money", "harness:Unused"],
        &[("test:LendTests", "harness:Seed"), ("harness:Seed", "harness:Money")],
    );
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED_APPARATUS, &["harness:Unused"], &["harness:Seed", "harness:Money"]);
}

// behavior-alpha-14-structure: Apparatus that only a file a suite loads imports, such as a helper of `playwright.config.ts`, gives no unreached apparatus finding
#[test]
fn a_loaded_file_reaches_apparatus() {
    let document = graph_of(&["loose:Config", "harness:Helper", "harness:Unused"], &[("loose:Config", "harness:Helper")]);
    let output = lint(&desk_that_loads(&["other/Config.txt"], &["other/Config.txt"], &document), 1);
    finds(&output, UNREACHED_APPARATUS, &["harness:Unused"], &["harness:Helper"]);
}

// behavior-alpha-14-structure: Apparatus that only a global unit references is reported as unreached apparatus
#[test]
fn a_global_unit_reaches_no_apparatus() {
    let document = graph_of(&["start-up:Program", "harness:Scene"], &[("start-up:Program", "harness:Scene")]);
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED_APPARATUS, &["harness:Scene"], &[]);
}

// behavior-alpha-14-structure: Apparatus that a suite loads gives no such finding
#[test]
fn loaded_apparatus_is_no_finding() {
    let document = graph_of(&["harness:StandIn", "harness:Unused"], &[]);
    let output = lint(&desk_that_loads(&["harness/StandIn.txt"], &["harness/StandIn.txt"], &document), 1);
    finds(&output, UNREACHED_APPARATUS, &["harness:Unused"], &["harness:StandIn"]);
}

// behavior-alpha-14-structure: An apparatus unit that implements a member of an apparatus interface that a test calls gives no unreached apparatus finding
#[test]
fn a_call_through_an_apparatus_interface_reaches_apparatus() {
    let document = graph(
        &units(&["test:LendTests", "harness:IBank", "harness:FakeBank", "harness:Unused"]),
        &[calls("test:LendTests", "harness:IBank", "Pay")],
        json!({ "implementations": [implementation("harness:FakeBank", "harness:IBank", "Desk.Tests.IBank", &["Pay"])] }),
    );
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED_APPARATUS, &["harness:Unused"], &["harness:FakeBank", "harness:IBank"]);
}

// behavior-alpha-14-structure: An apparatus unit whose only path is a call through an interface of a code role is reported as unreached apparatus
#[test]
fn an_interface_of_code_reaches_no_apparatus() {
    let document = graph(
        &units(&["test:LendTests", "slice:Lend", "shared:IBank", "policy:Bank", "harness:FakeBank"]),
        &[calls("test:LendTests", "slice:Lend", "Run"), calls("slice:Lend", "shared:IBank", "Pay")],
        json!({ "implementations": [
            implementation("policy:Bank", "shared:IBank", "Desk.IBank", &["Pay"]),
            implementation("harness:FakeBank", "shared:IBank", "Desk.IBank", &["Pay"]),
        ] }),
    );
    let output = lint(&desk(&document), 1);
    finds(&output, UNREACHED_APPARATUS, &["harness:FakeBank"], &[]);
    not_reported(&output, &file_of("policy:Bank"), UNREACHED);
}

// behavior-alpha-14-structure: The finding for unreached apparatus has `rule` `apparatus-is-reached-or-loaded`
#[test]
fn the_finding_about_unreached_apparatus_has_its_id() {
    let findings = lint_json(&desk(&graph_of(&["harness:Unused"], &[])), 1);
    one_finding_of(&findings, "apparatus-is-reached-or-loaded", "harness/Unused.txt");
}

// Markers

const MARKED: &str = "# Check: sixth-loan-is-refused\n";
const SHARED_MARKED: &str = "suites/desk-checks/helper.test";
const TEST_MARKED: &str = "suites/desk-checks/lending.test";

/// A file of the suite with a marker at each of these lines.
fn marked_at(lines: &[usize]) -> String {
    let last = lines.iter().copied().max().unwrap_or(0).max(9);
    (1..=last).map(|line| if lines.contains(&line) { MARKED.to_string() } else { "a line\n".to_string() }).collect()
}

/// The lines of the markers that are reported in this file.
fn marker_lines(findings: &[serde_json::Value], file: &str) -> Vec<u64> {
    let mut lines: Vec<u64> = findings
        .iter()
        .filter(|finding| finding["rule"] == "a-marked-test-stands-in-a-test-unit" && finding["file"] == file)
        .map(|finding| finding["line"].as_u64().unwrap_or_else(|| panic!("no line: {finding:#}")))
        .collect();
    lines.sort_unstable();
    lines
}

// behavior-alpha-14-structure: It reports a marker that stands in a unit of a role other than test
// behavior-alpha-14-structure: A marker in a unit of the role test gives no finding
#[test]
fn a_marker_outside_the_role_test_is_reported() {
    for spec in ["slice:Lend", "setup:Setup", "shared:Money", "policy:Limit", "start-up:Program", "loose:Script", "harness:Seed"] {
        let document = graph(
            &[unit_at(spec, SHARED_MARKED, 1, 9), unit_at("test:LendingTests", TEST_MARKED, 1, 9)],
            &[],
            json!({}),
        );
        let marked = marked_at(&[3]);
        let repo = desk_with(MANAGED, &[(SHARED_MARKED, &marked), (TEST_MARKED, &marked)], &document);
        let output = lint(&repo, 1);
        reported(&output, SHARED_MARKED, MARKER);
        not_reported(&output, TEST_MARKED, MARKER);
    }
}

// behavior-alpha-14-structure: The finding for such a marker has the `file` and `line` of the marker
// behavior-alpha-14-structure: The finding for a marker in a unit of a role other than test has `rule` `a-marked-test-stands-in-a-test-unit`
#[test]
fn the_finding_about_a_marker_stands_at_the_marker() {
    let document = graph(&[unit_at("shared:Money", SHARED_MARKED, 1, 9)], &[], json!({}));
    let repo = desk_with(MANAGED, &[(SHARED_MARKED, &marked_at(&[4, 7]))], &document);
    let findings = lint_json(&repo, 1);
    assert_eq!(marker_lines(&findings, SHARED_MARKED), [4, 7], "{findings:#?}");
}

// behavior-alpha-14-structure: It reports a marker in an apparatus unit of a file that also holds a test unit
// behavior-alpha-14-structure: A marker in the test unit of such a file gives no finding
#[test]
fn a_marker_is_judged_by_the_unit_that_holds_its_line() {
    let document = graph(
        &[unit_at("test:LendingTests", TEST_MARKED, 1, 3), unit_at("harness:Seed", TEST_MARKED, 4, 9)],
        &[],
        json!({}),
    );
    let repo = desk_with(MANAGED, &[(TEST_MARKED, &marked_at(&[2, 5]))], &document);
    let findings = lint_json(&repo, 1);
    assert_eq!(marker_lines(&findings, TEST_MARKED), [5], "{findings:#?}");
}

// behavior-alpha-14-structure: It reports a marker in a file that no kind claims
#[test]
fn a_marker_in_an_unclaimed_file_is_reported() {
    let document = graph(&[], &[], json!({ "unclaimed": [SHARED_MARKED] }));
    let repo = desk_with(MANAGED, &[(SHARED_MARKED, &marked_at(&[2]))], &document);
    let findings = lint_json(&repo, 1);
    assert_eq!(marker_lines(&findings, SHARED_MARKED), [2], "{findings:#?}");
}

// behavior-alpha-14-structure: It reports a marker that stands outside every unit of its file
#[test]
fn a_marker_outside_every_unit_is_reported() {
    let document = graph(&[unit_at("test:LendingTests", TEST_MARKED, 3, 5)], &[], json!({}));
    let repo = desk_with(MANAGED, &[(TEST_MARKED, &marked_at(&[1, 4, 8]))], &document);
    let findings = lint_json(&repo, 1);
    assert_eq!(marker_lines(&findings, TEST_MARKED), [1, 8], "{findings:#?}");
}

// behavior-alpha-14-structure: A marker in a file that the graph builder does not read gives no finding
#[test]
fn a_marker_in_a_file_that_is_not_read_is_no_finding() {
    let document = graph(&[unit_at("shared:Money", SHARED_MARKED, 1, 9)], &[], json!({}));
    let unread = "suites/desk-checks/script.test";
    let marked = marked_at(&[3]);
    let repo = desk_with(MANAGED, &[(SHARED_MARKED, &marked), (unread, &marked)], &document);
    let output = lint(&repo, 1);
    reported(&output, SHARED_MARKED, MARKER);
    not_reported(&output, unread, MARKER);
}

// behavior-alpha-14-structure: Outside the managed folders such a marker is shown, and the command ends with status 0
#[test]
fn a_marker_outside_the_managed_folders_only_warns() {
    let document = graph(
        &[unit_at("shared:Money", SHARED_MARKED, 1, 9), unit("test:MoneyTests")],
        &[json!({ "from": "MoneyTests", "to": "Money", "member": "Run", "file": file_of("test:MoneyTests"), "line": 3 })],
        json!({}),
    );
    let repo = desk_with("managed = [\"desk\"]\n", &[(SHARED_MARKED, &marked_at(&[3]))], &document);
    let output = lint(&repo, 0);
    reported(&output, SHARED_MARKED, MARKER);
}
