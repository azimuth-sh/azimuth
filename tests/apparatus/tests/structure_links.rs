//! The behaviors of step 17 of docs/increments/alpha-14-structure.md on links and on `[[reads]]`:
//! where a need meets an offer, the built-in fact `link`, what a link reaches, and the findings
//! about the files that code reads by path. The builder is `test-graph-builder`, which prints the
//! document a test wrote.
//!
//! The fact `link` is seen through rules over it, each `level = "warn"` unless a test says
//! otherwise, so it needs no planted case. A link row stands at the need. A test that expects no
//! link or finding also holds one that the same rule reports, so it cannot pass because the rule
//! did not run.

use azimuth_tests::*;

const UNREACHED: &str = "Unreached code is a finding.";
const PATTERN_ID: &str = "a-reads-pattern-matches-a-file";
const READER_ID: &str = "a-reader-is-a-unit";

/// Each kind with its folder, its role and its further lines.
const KINDS: [(&str, &str, &str, &str); 7] = [
    ("slice", "desk", "operation", ""),
    ("route", "routes", "operation", "side = \"server\"\n"),
    ("page", "pages", "operation", ""),
    ("client", "client", "shared", "side = \"browser\"\n"),
    ("server-code", "server", "shared", "side = \"server\"\n"),
    ("shared", "shared", "shared", ""),
    ("test", "tests", "test", ""),
];

// The graph

fn kind_of(spec: &str) -> (&'static str, &'static str, &'static str, &str) {
    let (kind, name) = spec.split_once(':').unwrap_or_else(|| panic!("`{spec}` is not kind:Name"));
    let (kind, folder, role, _) = KINDS
        .into_iter()
        .find(|(known, ..)| *known == kind)
        .unwrap_or_else(|| panic!("no kind `{kind}`"));
    (kind, folder, role, name)
}

/// The file of a unit, given as `kind:Name`, under the folder of its area. An empty area is the
/// root.
fn file_in(area: &str, spec: &str) -> String {
    let (_, folder, _, name) = kind_of(spec);
    match area {
        "" => format!("{folder}/{name}.txt"),
        area => format!("{area}/{folder}/{name}.txt"),
    }
}

fn name_of(spec: &str) -> &str {
    kind_of(spec).3
}

fn units_in(area: &str, specs: &[&str]) -> Vec<serde_json::Value> {
    specs
        .iter()
        .map(|spec| {
            let (kind, _, role, name) = kind_of(spec);
            json!({ "name": name, "kind": kind, "role": role,
                "files": [{ "file": file_in(area, spec), "first_line": 1, "last_line": 9 }] })
        })
        .collect()
}

fn reference_in(area: &str, from: &str, to: &str) -> serde_json::Value {
    json!({ "from": name_of(from), "to": name_of(to), "member": "Run", "file": file_in(area, from), "line": 3 })
}

/// `address` names the component first, as `api: GET /api/loans`.
fn need(area: &str, unit: &str, kind: &str, address: &str, line: u64) -> serde_json::Value {
    json!({ "unit": name_of(unit), "kind": kind, "address": address, "file": file_in(area, unit), "line": line })
}

fn route_need(area: &str, unit: &str, address: &str, line: u64) -> serde_json::Value {
    need(area, unit, "route", address, line)
}

/// `address` is written without the component, which the core adds.
fn offer(area: &str, unit: &str, kind: &str, address: &str) -> serde_json::Value {
    json!({ "unit": name_of(unit), "kind": kind, "address": address, "file": file_in(area, unit), "line": 4 })
}

fn route_offer(area: &str, unit: &str, address: &str) -> serde_json::Value {
    offer(area, unit, "route", address)
}

// The repositories

fn kinds() -> String {
    KINDS
        .iter()
        .map(|(kind, folder, role, lines)| {
            format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"**/{folder}/{{Name}}.txt\" }}\nunit_name = \"{{Name}}\"\n{lines}")
        })
        .collect()
}

/// A rule that only warns, which forbids the rows of `link` that `test` picks. An empty `test`
/// picks every row.
fn link_rule(id: &str, test: &str) -> String {
    let picked = if test.is_empty() { String::new() } else { format!(", where = [{{ {test} }}]") };
    format!("\n[[rule]]\nid = \"{id}\"\nlevel = \"warn\"\nsays = \"No such link.\"\nforbidden = {{ fact = \"link\"{picked} }}\n")
}

const ANY_LINK: &str = "no-link";

/// The desk, whose component `desk` has one area at the root. `top` holds the keys of the top level
/// of the profile, and `tail` its further tables.
fn desk_with(top: &str, tail: &str, files: &[(&str, &str)], document: &serde_json::Value) -> Repo {
    let profile = format!("{top}\n[builder]\ncommand = \"test-graph-builder --document ../graph.json\"\n{}{tail}", kinds());
    let repo = Repo::desk_with_profile(&profile, files);
    repo.write_graph("graph.json", document);
    repo
}

/// The components `api` and `website`, each with its area of the same name. `builder` holds further
/// arguments of the builder of `website`.
struct Payouts {
    top: [String; 2],
    website_builder: String,
    website_rules: String,
    api: serde_json::Value,
    website: serde_json::Value,
}

impl Payouts {
    fn new(api: serde_json::Value, website: serde_json::Value) -> Payouts {
        Payouts { top: [String::new(), String::new()], website_builder: String::new(), website_rules: String::new(), api, website }
    }

    fn repo(&self, files: &[(&str, &str)]) -> Repo {
        let repo = Repo::two_areas_with_graphs(&self.api, &self.website);
        let parts = [("api", &self.top[0], "", ""), ("website", &self.top[1], self.website_builder.as_str(), self.website_rules.as_str())];
        for (area, top, arguments, rules) in parts {
            let graph = repo.beside(&format!("{area}.json"));
            let builder = graph_builder_table(&format!("--document {}{arguments}", graph.display()));
            repo.write(&format!("azimuth/structure/{area}.toml"), &format!("{top}\n{builder}\n{}{rules}", kinds()));
        }
        for (path, text) in files {
            repo.write(path, text);
        }
        repo.commit_all("the profiles of the two areas");
        repo
    }
}

// The findings

fn lint(repo: &Repo, status: i32) -> Output {
    let output = repo.azimuth(&["structure", "lint"]);
    output.expect_status(status);
    output
}

fn lint_json(repo: &Repo, status: i32) -> Vec<serde_json::Value> {
    let output = repo.azimuth(&["structure", "lint", "--json"]);
    output.expect_status(status);
    let document = output.json();
    assert_eq!(document["format"], "structure-lint-1", "{document:#}");
    document["findings"].as_array().cloned().unwrap_or_else(|| panic!("no findings list: {document:#}"))
}

fn of_rule<'a>(findings: &'a [serde_json::Value], rule: &str) -> Vec<&'a serde_json::Value> {
    findings.iter().filter(|finding| finding["rule"] == rule).collect()
}

/// The place of each finding of the rule, in order.
fn places(findings: &[serde_json::Value], rule: &str) -> Vec<(String, u64)> {
    let mut places: Vec<(String, u64)> = of_rule(findings, rule)
        .into_iter()
        .map(|finding| {
            let file = finding["file"].as_str().unwrap_or_else(|| panic!("no file: {finding:#}"));
            let line = finding["line"].as_u64().unwrap_or_else(|| panic!("no line: {finding:#}"));
            (file.to_string(), line)
        })
        .collect();
    places.sort();
    places
}

fn at(file: &str, lines: &[u64]) -> Vec<(String, u64)> {
    lines.iter().map(|line| (file.to_string(), *line)).collect()
}

/// Lint reports a link row for the needs of `test:LendTests` at these lines and no others.
fn links_of_the_desk(top: &str, needs: &[serde_json::Value], offers: &[serde_json::Value], lines: &[u64]) {
    let document = graph_document(json!({
        "units": units_in("", &["test:LendTests", "slice:Lend"]),
        "needs": needs,
        "offers": offers,
    }));
    let findings = lint_json(&desk_with(top, &link_rule(ANY_LINK, ""), &[], &document), 0);
    assert_eq!(places(&findings, ANY_LINK), at(&file_in("", "test:LendTests"), lines), "{findings:#?}");
}

fn desk_need(address: &str, line: u64) -> serde_json::Value {
    route_need("", "test:LendTests", address, line)
}

fn desk_offer(address: &str) -> serde_json::Value {
    route_offer("", "slice:Lend", address)
}

// Where a need meets an offer

// behavior-alpha-14-structure: A need and an offer of the same kind, component and address give a row of the fact `link`
#[test]
fn a_need_that_meets_an_offer_is_a_link() {
    links_of_the_desk("", &[desk_need("desk: GET /loans", 5)], &[desk_offer("GET /loans")], &[5]);
}

// behavior-alpha-14-structure: A need and an offer of different kinds give no `link` row
#[test]
fn a_need_of_another_kind_than_the_offer_is_no_link() {
    links_of_the_desk(
        "link_kinds = [\"grpc\"]\n",
        &[need("", "test:LendTests", "grpc", "desk: GET /loans", 5), desk_need("desk: GET /books", 6)],
        &[desk_offer("GET /loans"), desk_offer("GET /books")],
        &[6],
    );
}

// behavior-alpha-14-structure: A need and an offer of different components give no `link` row
#[test]
fn a_need_of_another_component_than_the_offer_is_no_link() {
    let api = graph_document(json!({
        "units": units_in("api", &["slice:Lend"]),
        "offers": [route_offer("api", "slice:Lend", "GET /loans"), route_offer("api", "slice:Lend", "GET /books")],
    }));
    let website = graph_document(json!({
        "units": units_in("website", &["client:Client"]),
        "needs": [
            route_need("website", "client:Client", "website: GET /loans", 5),
            route_need("website", "client:Client", "api: GET /books", 6),
        ],
    }));
    let mut payouts = Payouts::new(api, website);
    payouts.website_rules = link_rule(ANY_LINK, "");
    let findings = lint_json(&payouts.repo(&[]), 0);
    assert_eq!(places(&findings, ANY_LINK), at(&file_in("website", "client:Client"), &[6]), "{findings:#?}");
}

// behavior-alpha-14-structure: A need and an offer of different addresses give no `link` row
#[test]
fn a_need_of_another_address_than_the_offer_is_no_link() {
    links_of_the_desk(
        "",
        &[
            desk_need("desk: GET /loans", 5),
            desk_need("desk: POST /loans", 6),
            desk_need("desk: GET /loans/archive", 7),
            desk_need("desk: GET /books", 8),
        ],
        &[desk_offer("GET /loans")],
        &[5],
    );
}

// behavior-alpha-14-structure: A parameter in the offer's path matches a segment of the need's path
#[test]
fn a_parameter_of_the_offer_matches_a_segment() {
    links_of_the_desk(
        "",
        &[
            desk_need("desk: GET /loans/42", 5),
            desk_need("desk: GET /loans/late-ones", 6),
            desk_need("desk: GET /readers/7/loans/3", 7),
        ],
        &[desk_offer("GET /loans/{id}"), desk_offer("GET /readers/{reader}/loans/{loan}")],
        &[5, 6, 7],
    );
}

// behavior-alpha-14-structure: A parameter in the offer's path does not match two segments
#[test]
fn a_parameter_of_the_offer_stands_for_one_segment() {
    links_of_the_desk(
        "",
        &[
            desk_need("desk: GET /loans/42", 5),
            desk_need("desk: GET /loans/42/renew", 6),
            desk_need("desk: GET /loans/42/7", 7),
            desk_need("desk: GET /loans", 8),
            desk_need("desk: GET /books/42", 9),
        ],
        &[desk_offer("GET /loans/{id}")],
        &[5],
    );
}

// behavior-alpha-14-structure: A need and an offer of a kind from `link_kinds` are matched as a route is
#[test]
fn a_further_link_kind_is_matched_as_a_route_is() {
    let lend = "desk: library.v1.Loans/Lend";
    let document = graph_document(json!({
        "units": units_in("", &["test:LendTests", "slice:Lend"]),
        "needs": [
            need("", "test:LendTests", "grpc", lend, 5),
            need("", "test:LendTests", "grpc", "desk: library.v1.Loans/Return", 6),
            desk_need(lend, 7),
        ],
        "offers": [offer("", "slice:Lend", "grpc", "library.v1.Loans/Lend")],
    }));
    let rules = format!("{}{}", link_rule(ANY_LINK, ""), link_rule("no-grpc-link", "kind = \"grpc\""));
    let findings = lint_json(&desk_with("link_kinds = [\"grpc\"]\n", &rules, &[], &document), 0);
    let lines = at(&file_in("", "test:LendTests"), &[5]);
    assert_eq!(places(&findings, ANY_LINK), lines, "{findings:#?}");
    assert_eq!(places(&findings, "no-grpc-link"), lines, "{findings:#?}");
}

// The columns of a link row

/// A browser unit and a server unit of `website` call `api`, the browser unit also calls `website`,
/// and a unit with no side calls `api`.
fn sides() -> (serde_json::Value, serde_json::Value) {
    let api = graph_document(json!({
        "units": units_in("api", &["route:Loans"]),
        "offers": [route_offer("api", "route:Loans", "GET /loans")],
    }));
    let website = graph_document(json!({
        "units": units_in("website", &["client:Browser", "server-code:Server", "shared:Plain", "route:Pages"]),
        "needs": [
            route_need("website", "client:Browser", "api: GET /loans", 5),
            route_need("website", "client:Browser", "website: GET /session", 6),
            route_need("website", "server-code:Server", "api: GET /loans", 7),
            route_need("website", "shared:Plain", "api: GET /loans", 8),
        ],
        "offers": [route_offer("website", "route:Pages", "GET /session")],
    }));
    (api, website)
}

fn browser() -> String {
    file_in("website", "client:Browser")
}

/// The links of `sides` that each rule over `link` reports, as the rules of `website`.
fn link_findings(rules: &[(&str, &str)]) -> Vec<serde_json::Value> {
    let (api, website) = sides();
    let mut payouts = Payouts::new(api, website);
    payouts.website_rules = rules.iter().map(|(id, test)| link_rule(id, test)).collect();
    lint_json(&payouts.repo(&[]), 0)
}

// behavior-alpha-14-structure: A `link` row holds `kind`, `address`, `from_component`, `from_side`, `to_component` and `to_side`
#[test]
fn a_link_row_holds_its_columns() {
    let findings = link_findings(&[
        (
            "every-column",
            "kind = \"route\", from_component = \"website\", from_side = \"browser\", to_component = \"api\", to_side = \"server\"",
        ),
        ("to-website", "to_component = \"website\""),
    ]);
    assert_eq!(places(&findings, "every-column"), at(&browser(), &[5]), "{findings:#?}");
    assert_eq!(places(&findings, "to-website"), at(&browser(), &[6]), "{findings:#?}");
    let message = of_rule(&findings, "every-column")[0]["message"].as_str().expect("a message").to_string();
    for part in ["address = ", "GET /loans"] {
        assert!(message.contains(part), "no {part:?} in {message:?}");
    }
}

// behavior-alpha-14-structure: The `from_side` of a `link` row is the `side` of the kind of the unit that has the need
#[test]
fn the_from_side_is_the_side_of_the_unit_with_the_need() {
    let findings = link_findings(&[("from-browser", "from_side = \"browser\""), ("from-server", "from_side = \"server\"")]);
    assert_eq!(places(&findings, "from-browser"), at(&browser(), &[5, 6]), "{findings:#?}");
    assert_eq!(places(&findings, "from-server"), at(&file_in("website", "server-code:Server"), &[7]), "{findings:#?}");
}

const BROWSER_TO_API: &str = "from_side = \"browser\", to_component = \"api\"";

// behavior-alpha-14-structure: A rule that forbids `link` rows with `from_side = "browser"` and `to_component = "api"` reports such a link
#[test]
fn a_rule_reports_a_link_from_the_browser_to_the_api() {
    let findings = link_findings(&[("browser-calls-no-api", BROWSER_TO_API)]);
    assert_eq!(places(&findings, "browser-calls-no-api"), at(&browser(), &[5]), "{findings:#?}");
}

// behavior-alpha-14-structure: A rule that forbids `link` rows with `from_side = "browser"` and `to_component = "api"` reports such a link
#[test]
fn an_enforced_link_rule_is_proven_by_a_planted_case_that_calls_the_other_component() {
    const PLANTED: &str = "website/planted/Call.txt";
    let (api, website) = sides();
    let mut payouts = Payouts::new(api, website);
    payouts.top[1] = "managed = [\"website\"]\n".to_string();
    payouts.website_builder = format!(" --add {PLANTED} ../add.json");
    payouts.website_rules = format!(
        "\n[[rule]]\nid = \"browser-calls-no-api\"\nsays = \"The browser calls no api.\"\nforbidden = {{ fact = \"link\", where = [{{ {BROWSER_TO_API} }}] }}\nplanted = \"azimuth/structure/planted/browser\"\n"
    );
    let case = format!("# azimuth-planted path={PLANTED}\nthe browser calls the api\n");
    let repo = payouts.repo(&[("azimuth/structure/planted/browser/call.txt", &case)]);
    repo.write_graph("add.json", &json!({
        "units": [{ "name": "PlantedCall", "kind": "client", "role": "shared",
            "files": [{ "file": PLANTED, "first_line": 1, "last_line": 9 }] }],
        "needs": [{ "unit": "PlantedCall", "kind": "route", "address": "api: GET /loans", "file": PLANTED, "line": 2 }],
    }));
    let findings = lint_json(&repo, 1);
    assert_eq!(places(&findings, "browser-calls-no-api"), at(&browser(), &[5]), "{findings:#?}");
    assert!(of_rule(&findings, "a-planted-case-is-reported").is_empty(), "{findings:#?}");
}

// What a link reaches

const MANAGED: &str = "managed = [\".\"]\n";

fn finds_unreached(output: &Output, area: &str, reported: &[&str], not_reported: &[&str]) {
    let has = |spec: &str| {
        let place = format!("{}:", file_in(area, spec));
        output.stdout.lines().any(|line| line.contains(&place) && line.contains(UNREACHED))
    };
    for spec in reported {
        assert!(has(spec), "{spec} is not reported as unreached:\n{}", output.text());
    }
    for spec in not_reported {
        assert!(!has(spec), "{spec} is reported as unreached:\n{}", output.text());
    }
}

// behavior-alpha-14-structure: A unit that a link from a reached unit reaches gives no such finding
#[test]
fn a_link_from_a_reached_unit_reaches() {
    let document = graph_document(json!({
        "units": units_in("", &["test:LendTests", "slice:Lend", "shared:Money", "slice:Orphan"]),
        "references": [reference_in("", "slice:Lend", "shared:Money")],
        "needs": [desk_need("desk: GET /loans/42", 5)],
        "offers": [desk_offer("GET /loans/{id}"), route_offer("", "slice:Orphan", "GET /books")],
    }));
    let output = lint(&desk_with(MANAGED, "", &[], &document), 1);
    finds_unreached(&output, "", &["slice:Orphan"], &["slice:Lend", "shared:Money"]);
}

// behavior-alpha-14-structure: A unit that a link from a reached unit reaches gives no such finding
#[test]
fn a_link_reaches_into_another_component() {
    let api = graph_document(json!({
        "units": units_in("api", &["slice:GetLoan", "shared:Money", "slice:Orphan"]),
        "references": [reference_in("api", "slice:GetLoan", "shared:Money")],
        "offers": [route_offer("api", "slice:GetLoan", "GET /api/loans/{id}")],
    }));
    let website = graph_document(json!({
        "units": units_in("website", &["test:PageTests", "page:LoanPage"]),
        "references": [reference_in("website", "test:PageTests", "page:LoanPage")],
        "needs": [route_need("website", "page:LoanPage", "api: GET /api/loans/42", 5)],
    }));
    let mut payouts = Payouts::new(api, website);
    payouts.top = [MANAGED.to_string(), MANAGED.to_string()];
    let output = lint(&payouts.repo(&[]), 1);
    finds_unreached(&output, "api", &["slice:Orphan"], &["slice:GetLoan", "shared:Money"]);
    finds_unreached(&output, "website", &[], &["page:LoanPage"]);
}

// behavior-alpha-14-structure: A unit that only a link from an unreached unit reaches is reported as unreached code
#[test]
fn a_link_from_an_unreached_unit_reaches_nothing() {
    let document = graph_document(json!({
        "units": units_in("", &["test:LendTests", "slice:Lend", "shared:Caller", "slice:Offered", "slice:Ping", "slice:Pong"]),
        "needs": [
            desk_need("desk: GET /loans", 5),
            route_need("", "shared:Caller", "desk: GET /books", 6),
            route_need("", "slice:Ping", "desk: GET /pong", 7),
            route_need("", "slice:Pong", "desk: GET /ping", 8),
        ],
        "offers": [
            desk_offer("GET /loans"),
            route_offer("", "slice:Offered", "GET /books"),
            route_offer("", "slice:Ping", "GET /ping"),
            route_offer("", "slice:Pong", "GET /pong"),
        ],
    }));
    let output = lint(&desk_with(MANAGED, "", &[], &document), 1);
    finds_unreached(&output, "", &["shared:Caller", "slice:Offered", "slice:Ping", "slice:Pong"], &["slice:Lend"]);
}

// Files that code reads by path

const TEMPLATE: (&str, &str) = ("desk/templates/loans.txt", "a template\n");
const CONCERN: &str = "azimuth/structure/concern.toml";

fn reads(files: &str, by: &str) -> String {
    format!("\n[[reads]]\n# the templates\n\nfiles = \"{files}\"\nby = \"{by}\"\n")
}

fn reader_graph() -> serde_json::Value {
    graph_document(json!({ "units": units_in("", &["shared:Reader"]) }))
}

/// The desk with a template, the unit `Reader` and these entries in its structure profile.
fn desk_that_reads(top: &str, entries: &str) -> Repo {
    desk_with(top, entries, &[TEMPLATE], &reader_graph())
}

/// The messages of the findings of the rule.
fn messages(findings: &[serde_json::Value], rule: &str) -> Vec<String> {
    let mut messages: Vec<String> = of_rule(findings, rule)
        .into_iter()
        .map(|finding| finding["message"].as_str().expect("a message").to_string())
        .collect();
    messages.sort();
    messages
}

// behavior-alpha-14-structure: It reports a `[[reads]]` pattern that matches no file
#[test]
fn a_reads_pattern_with_no_file_is_reported() {
    // A pattern starts at the root, so `templates/**` misses the files under `desk/templates`.
    let entries = [
        reads("desk/templates/**", "Reader"),
        reads("desk/templates/*.txt", "Reader"),
        reads(TEMPLATE.0, "Reader"),
        reads("desk/letters/**", "Reader"),
        reads("templates/**", "Reader"),
    ]
    .concat();
    let repo = desk_that_reads("", &entries);
    let found = messages(&lint_json(&repo, 1), PATTERN_ID);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found[0].contains("desk/letters/**") || found[1].contains("desk/letters/**"), "{found:#?}");
    let output = lint(&repo, 1);
    assert!(output.stdout.contains("desk/letters/**"), "{}", output.text());
}

// behavior-alpha-14-structure: It reports a `[[reads]]` reader that is no unit
#[test]
fn a_reader_that_is_no_unit_is_reported() {
    let entries = [reads("desk/templates/**", "Reader"), reads("desk/templates/**", "Nobody")].concat();
    let repo = desk_that_reads("", &entries);
    let found = messages(&lint_json(&repo, 1), READER_ID);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("Nobody"), "{found:#?}");
    let output = lint(&repo, 1);
    assert!(output.stdout.contains("Nobody"), "{}", output.text());
}

/// The one finding of the rule stops the merge of a desk with no managed folder.
fn stops_the_merge(entry: &str, rule: &str) {
    let findings = lint_json(&desk_that_reads("", entry), 1);
    let found = of_rule(&findings, rule);
    assert_eq!(found.len(), 1, "{findings:#?}");
    assert_eq!(found[0]["stops_merge"], true, "{findings:#?}");
}

// behavior-alpha-14-structure: A `[[reads]]` pattern with no file stops the merge also where no folder is managed
#[test]
fn a_reads_pattern_with_no_file_stops_the_merge_with_no_managed_folder() {
    stops_the_merge(&reads("desk/letters/**", "Reader"), PATTERN_ID);
}

// behavior-alpha-14-structure: A `[[reads]]` reader that is no unit stops the merge also where no folder is managed
#[test]
fn a_reader_that_is_no_unit_stops_the_merge_with_no_managed_folder() {
    stops_the_merge(&reads("desk/templates/**", "Nobody"), READER_ID);
}

/// The line of the `[[reads]]` header at this position, counted from 0.
fn entry_line(text: &str, position: usize) -> u64 {
    let lines: Vec<usize> = text.lines().enumerate().filter(|(_, line)| *line == "[[reads]]").map(|(index, _)| index + 1).collect();
    lines[position] as u64
}

/// The second entry has no file and the third no unit.
fn two_faulty_entries() -> String {
    [reads("desk/templates/**", "Reader"), reads("desk/letters/**", "Reader"), reads("desk/templates/**", "Nobody")].concat()
}

fn stand_at(repo: &Repo, file: &str) {
    let findings = lint_json(repo, 1);
    let text = std::fs::read_to_string(repo.path(file)).expect("the file of the entries");
    assert_eq!(places(&findings, PATTERN_ID), at(file, &[entry_line(&text, 1)]), "{findings:#?}");
    assert_eq!(places(&findings, READER_ID), at(file, &[entry_line(&text, 2)]), "{findings:#?}");
}

// behavior-alpha-14-structure: The `file` of a finding about a `[[reads]]` entry of the structure profile is the structure profile, and its `line` is where the entry starts
#[test]
fn a_reads_finding_stands_at_its_entry_in_the_profile() {
    let repo = desk_that_reads("", &two_faulty_entries());
    stand_at(&repo, "azimuth/structure/desk.toml");
}

// behavior-alpha-14-structure: The `file` of a finding about a `[[reads]]` entry of a concern file is that concern file, and its `line` is where the entry starts
#[test]
fn a_reads_finding_stands_at_its_entry_in_the_concern_file() {
    let concern = format!("# the files that the desk reads\n{}", two_faulty_entries());
    let top = format!("include = [\"{CONCERN}\"]\n");
    let repo = desk_with(&top, "", &[TEMPLATE, (CONCERN, &concern)], &reader_graph());
    stand_at(&repo, CONCERN);
}

// behavior-alpha-14-structure: The finding for a `[[reads]]` pattern with no file has `rule` `a-reads-pattern-matches-a-file`
#[test]
fn the_finding_about_a_pattern_has_its_id() {
    let findings = lint_json(&desk_that_reads("", &reads("desk/letters/**", "Reader")), 1);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(findings[0]["rule"], PATTERN_ID, "{findings:#?}");
}

// behavior-alpha-14-structure: The finding for a `[[reads]]` reader that is no unit has `rule` `a-reader-is-a-unit`
#[test]
fn the_finding_about_a_reader_has_its_id() {
    let findings = lint_json(&desk_that_reads("", &reads("desk/templates/**", "Nobody")), 1);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(findings[0]["rule"], READER_ID, "{findings:#?}");
}

// Holes in the path of a need, step 23 of docs/increments/graph-builder-dotnet.md

// behavior-graph-builder-dotnet: A need segment that is only a hole meets an offer segment of fixed text (core)
#[test]
fn a_hole_of_a_need_meets_a_fixed_segment() {
    links_of_the_desk(
        "",
        &[desk_need("desk: GET /loans/{}", 5), desk_need("desk: GET /books/{}", 6)],
        &[desk_offer("GET /loans/summary")],
        &[5],
    );
}

// behavior-graph-builder-dotnet: A need segment `export-{}.csv` meets an offer parameter `{name}` (core)
#[test]
fn a_segment_with_a_hole_meets_a_parameter() {
    links_of_the_desk(
        "",
        &[desk_need("desk: GET /loans/export-{}.csv", 5)],
        &[desk_offer("GET /loans/{name}")],
        &[5],
    );
}

// behavior-graph-builder-dotnet: A need segment `{id}` meets the offer segment `summary`, because the name of a need's hole counts for nothing (core)
#[test]
fn the_name_of_a_hole_counts_for_nothing() {
    links_of_the_desk(
        "",
        &[desk_need("desk: GET /loans/{id}", 5)],
        &[desk_offer("GET /loans/summary")],
        &[5],
    );
}

// behavior-graph-builder-dotnet: A need segment `export-{}.csv` meets an offer segment of fixed text that fills its hole, such as `export-june.csv` (core)
#[test]
fn a_segment_with_a_hole_meets_the_text_that_fills_it() {
    links_of_the_desk(
        "",
        &[
            desk_need("desk: GET /loans/export-{}.csv", 5),
            desk_need("desk: GET /loans/report-{}.csv", 6),
            desk_need("desk: GET /loans/export-{month}.pdf", 7),
        ],
        &[desk_offer("GET /loans/export-june.csv")],
        &[5],
    );
}

// behavior-graph-builder-dotnet: A need for `/api/payouts/export-{}.csv` does not meet the offer `GET /api/payouts/summary`
#[test]
fn the_fixed_text_of_a_segment_keeps_it_from_another_segment() {
    links_of_the_desk(
        "",
        &[
            desk_need("desk: GET /api/payouts/export-{}.csv", 5),
            desk_need("desk: GET /api/payouts/{}", 6),
        ],
        &[desk_offer("GET /api/payouts/summary")],
        &[6],
    );
}
