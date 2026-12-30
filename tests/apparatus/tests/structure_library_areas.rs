//! Step 26b of docs/increments/library-areas.md: what the core does with a library area, which has a
//! structure profile and no component. The builder is `test-graph-builder`, which prints the
//! document a test wrote.
//!
//! A test that expects no finding or row also holds one that the same run reports, so it cannot
//! pass because nothing ran. The fact `link` is seen through rules over it in the profile of the
//! area that holds the need.

use azimuth_tests::*;
use serde_json::Value;

const OFFERS_ID: &str = "an-area-of-no-component-offers-nothing";
const REFERENCE_ID: &str = "code-references-only-its-own-component-and-libraries";
const SIDE_ID: &str = "a-library-link-end-has-a-declared-side";

/// Each kind with its folder, its role and its further lines.
const KINDS: [(&str, &str, &str, &str); 7] = [
    ("slice", "desk", "operation", ""),
    ("route", "routes", "operation", "side = \"server\"\n"),
    (
        "client-component",
        "client",
        "shared",
        "side = \"browser\"\n",
    ),
    ("shared", "shared", "shared", ""),
    ("start-up", "root", "global", ""),
    ("test", "tests", "test", ""),
    ("harness", "harness", "apparatus", ""),
];

// The graph

fn kind_of(spec: &str) -> (&'static str, &'static str, &'static str, &str) {
    let (kind, name) = spec
        .split_once(':')
        .unwrap_or_else(|| panic!("`{spec}` is not kind:Name"));
    let (kind, folder, role, _) = KINDS
        .into_iter()
        .find(|(known, ..)| *known == kind)
        .unwrap_or_else(|| panic!("no kind `{kind}`"));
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

/// Each unit in its own file, on the lines 5 to 9.
fn units_in(area: &str, specs: &[&str]) -> Vec<Value> {
    specs
        .iter()
        .map(|spec| {
            let (kind, _, role, name) = kind_of(spec);
            json!({ "name": name, "kind": kind, "role": role,
                "files": [{ "file": file_in(area, spec), "first_line": 5, "last_line": 9 }] })
        })
        .collect()
}

fn reference_in(area: &str, from: &str, to: &str) -> Value {
    json!({ "from": name_of(from), "to": name_of(to), "member": "Run", "file": file_in(area, from), "line": 6 })
}

/// A reference of a unit of `area` to the unit `to` of the area `into`.
fn reference_into(area: &str, from: &str, into: &str, to: &str) -> Value {
    reference_to_file(area, from, &file_in(into, to))
}

fn reference_to_file(area: &str, from: &str, to_file: &str) -> Value {
    json!({ "from": name_of(from), "to_file": to_file, "to_line": 6, "member": "Run", "file": file_in(area, from), "line": 7 })
}

/// `address` names the component first, as `api: GET /api/payouts`.
fn need(area: &str, unit: &str, address: &str, line: u64) -> Value {
    json!({ "unit": name_of(unit), "kind": "route", "address": address, "file": file_in(area, unit), "line": line })
}

/// `address` is written without the component.
fn offer(area: &str, unit: &str, address: &str) -> Value {
    json!({ "unit": name_of(unit), "kind": "route", "address": address, "file": file_in(area, unit), "line": 4 })
}

// The repository

struct Area {
    name: &'static str,
    document: Value,
    /// Whether the folder of the area is a managed folder.
    managed: bool,
    rules: String,
}

fn area(name: &'static str, lists: Value) -> Area {
    Area {
        name,
        document: graph_document(lists),
        managed: false,
        rules: String::new(),
    }
}

impl Area {
    fn managed(mut self) -> Area {
        self.managed = true;
        self
    }

    fn with_rules(mut self, rules: &[(&str, &str)]) -> Area {
        self.rules = rules.iter().map(|(id, test)| link_rule(id, test)).collect();
        self
    }
}

/// A rule that only warns, which forbids the rows of `link` that `test` picks. An empty `test`
/// picks every row.
fn link_rule(id: &str, test: &str) -> String {
    let picked = if test.is_empty() {
        String::new()
    } else {
        format!(", where = [{{ {test} }}]")
    };
    format!("\n[[rule]]\nid = \"{id}\"\nlevel = \"warn\"\nsays = \"No such link.\"\nforbidden = {{ fact = \"link\"{picked} }}\n")
}

/// A component with its areas and the sides it declares.
type Component = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
);

const API: Component = ("api", &["api"], &[]);
const WEBSITE: Component = ("website", &["website"], &["browser", "server"]);
const WORKER: Component = ("worker", &["worker"], &[]);

fn list(items: &[&str]) -> String {
    items
        .iter()
        .map(|item| format!("\"{item}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A repository with these areas, each with a structure profile whose builder prints its document.
/// An area that no component lists is a library area.
fn payouts(components: &[Component], areas: &[Area]) -> Repo {
    let repo = Repo::in_new_folder("payouts", "main");
    let mut project = format!(
        "cli = \"{}\"\n\n[[repository]]\nname = \"payouts\"\ntarget = \"main\"\n",
        cli_version()
    );
    let mut repository = "model_repository = \"payouts\"\nname = \"payouts\"\n".to_string();
    for (name, held, sides) in components {
        let sides = if sides.is_empty() {
            String::new()
        } else {
            format!("sides = [{}]\n", list(sides))
        };
        project.push_str(&format!(
            "\n[[component]]\nname = \"{name}\"\nareas = [{}]\n{sides}",
            list(held)
        ));
    }
    let kinds: String = KINDS
        .iter()
        .map(|(kind, folder, role, lines)| {
            format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"**/{folder}/{{Name}}.txt\" }}\nunit_name = \"{{Name}}\"\n{lines}")
        })
        .collect();
    for Area {
        name,
        document,
        managed,
        rules,
    } in areas
    {
        project.push_str(&format!(
            "\n[[area]]\nname = \"{name}\"\nrepository = \"payouts\"\n"
        ));
        repository.push_str(&format!("\n[[area]]\nname = \"{name}\"\nmounts = [\"{name}\"]\nprofile = \"azimuth/structure/{name}.toml\"\n"));
        let graph = repo.beside(&format!("{name}.json"));
        let managed = if *managed {
            format!("managed = [\"{name}\"]\n\n")
        } else {
            String::new()
        };
        let builder = graph_builder_table(&format!("--document {}", graph.display()));
        repo.write(
            &format!("azimuth/structure/{name}.toml"),
            &format!("{managed}{builder}{kinds}{rules}"),
        );
        repo.write(&format!("{name}/readme.txt"), "the code of the area\n");
        repo.write_graph(&format!("{name}.json"), document);
    }
    repo.write(PROJECT_FILE, &project);
    repo.write(REPOSITORY_FILE, &repository);
    repo.commit_all("the payouts areas");
    repo
}

// What the commands print

fn entries_of(repo: &Repo, args: &[&str], field: &str) -> Vec<Value> {
    let output = repo.azimuth(args);
    output.expect_status(0);
    let document = output.json();
    document[field]
        .as_array()
        .cloned()
        .unwrap_or_else(|| panic!("no `{field}`: {document:#}"))
}

fn facts_of(repo: &Repo, field: &str) -> Vec<Value> {
    entries_of(repo, &["structure", "facts", "--json"], field)
}

/// The value of the field in each entry of the area, in order.
fn of_area(entries: &[Value], area: &str, field: &str) -> Vec<String> {
    let mut found: Vec<String> = entries
        .iter()
        .filter(|entry| entry["area"] == area)
        .map(|entry| {
            entry[field]
                .as_str()
                .unwrap_or_else(|| panic!("no `{field}`: {entry:#}"))
                .to_string()
        })
        .collect();
    found.sort();
    found
}

fn lint(repo: &Repo, status: i32) -> Vec<Value> {
    let output = repo.azimuth(&["structure", "lint", "--json"]);
    output.expect_status(status);
    let document = output.json();
    assert_eq!(document["format"], "structure-lint-1", "{document:#}");
    document["findings"]
        .as_array()
        .cloned()
        .unwrap_or_else(|| panic!("no findings list: {document:#}"))
}

fn of_rule<'a>(findings: &'a [Value], rule: &str) -> Vec<&'a Value> {
    findings
        .iter()
        .filter(|finding| finding["rule"] == rule)
        .collect()
}

/// The place of each finding of the rule, in order.
fn places(findings: &[Value], rule: &str) -> Vec<(String, u64)> {
    let mut places: Vec<(String, u64)> = of_rule(findings, rule)
        .into_iter()
        .map(|finding| {
            let file = finding["file"]
                .as_str()
                .unwrap_or_else(|| panic!("no file: {finding:#}"));
            let line = finding["line"]
                .as_u64()
                .unwrap_or_else(|| panic!("no line: {finding:#}"));
            (file.to_string(), line)
        })
        .collect();
    places.sort();
    places
}

fn at(file: &str, lines: &[u64]) -> Vec<(String, u64)> {
    lines.iter().map(|line| (file.to_string(), *line)).collect()
}

fn only_message(findings: &[Value], rule: &str) -> String {
    let found = of_rule(findings, rule);
    assert_eq!(found.len(), 1, "{findings:#?}");
    found[0]["message"].as_str().expect("a message").to_string()
}

// Reading a library area

/// `worker` calls `PayoutSchedule` of the library area `domain`, which calls a need of its own.
fn worker_and_domain() -> Repo {
    payouts(
        &[WORKER],
        &[
            area(
                "worker",
                json!({
                    "units": units_in("worker", &["slice:Run"]),
                    "references": [reference_into("worker", "slice:Run", "domain", "shared:PayoutSchedule")],
                }),
            ),
            area(
                "domain",
                json!({
                    "units": units_in("domain", &["shared:PayoutSchedule", "shared:Money"]),
                    "references": [reference_in("domain", "shared:PayoutSchedule", "shared:Money")],
                    "needs": [need("domain", "shared:PayoutSchedule", "api: GET /api/payouts", 8)],
                }),
            ),
        ],
    )
}

// behavior-library-areas: `azimuth structure units` lists the units of a library area under its area
#[test]
fn units_lists_the_units_of_a_library_area() {
    let units = entries_of(
        &worker_and_domain(),
        &["structure", "units", "--json"],
        "units",
    );
    assert_eq!(
        of_area(&units, "domain", "name"),
        ["Money", "PayoutSchedule"],
        "{units:#?}"
    );
}

// behavior-library-areas: `azimuth structure facts` prints the references and needs of a library area under its area
#[test]
fn facts_prints_the_references_and_needs_of_a_library_area() {
    let output = worker_and_domain().azimuth(&["structure", "facts", "--json"]);
    output.expect_status(0);
    let document = output.json();
    let list = |field: &str| {
        document[field]
            .as_array()
            .cloned()
            .unwrap_or_else(|| panic!("no `{field}`: {document:#}"))
    };
    assert_eq!(
        of_area(&list("references"), "domain", "to"),
        ["Money"],
        "{document:#}"
    );
    assert_eq!(
        of_area(&list("needs"), "domain", "address"),
        ["api: GET /api/payouts"],
        "{document:#}"
    );
}

// Offers of a library area

/// `api` offers one route and calls the route that `domain` maps to a handler of its own.
fn domain_offers(managed: bool) -> Repo {
    let domain = area(
        "domain",
        json!({
            "units": units_in("domain", &["route:MapSchedule"]),
            "offers": [offer("domain", "route:MapSchedule", "GET /api/payouts/schedule")],
        }),
    );
    payouts(
        &[API],
        &[
            area(
                "api",
                json!({
                    "units": units_in("api", &["route:Payouts", "test:PayoutTests"]),
                    "offers": [offer("api", "route:Payouts", "GET /api/payouts")],
                    "needs": [
                        need("api", "test:PayoutTests", "api: GET /api/payouts/schedule", 5),
                        need("api", "test:PayoutTests", "api: GET /api/payouts", 6),
                    ],
                }),
            )
            .with_rules(&[("no-link", "")]),
            if managed { domain.managed() } else { domain },
        ],
    )
}

fn offering_file() -> String {
    file_in("domain", "route:MapSchedule")
}

// behavior-library-areas: An offer that the graph of a library area holds is a finding of structure lint with `rule` `an-area-of-no-component-offers-nothing`, at the offer's file and line
#[test]
fn an_offer_of_a_library_area_is_a_finding() {
    let findings = lint(&domain_offers(false), 0);
    assert_eq!(
        places(&findings, OFFERS_ID),
        at(&offering_file(), &[4]),
        "{findings:#?}"
    );
}

// behavior-library-areas: `azimuth structure facts` prints no offer of a library area
#[test]
fn facts_prints_no_offer_of_a_library_area() {
    let offers = facts_of(&domain_offers(false), "offers");
    let printed: Vec<(&str, &str)> = offers
        .iter()
        .map(|entry| {
            (
                entry["area"].as_str().unwrap(),
                entry["address"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(printed, [("api", "api: GET /api/payouts")]);
}

// behavior-library-areas: A need whose address only an offer of a library area would meet gives no `link` row
#[test]
fn a_need_for_the_address_of_a_library_offer_is_no_link() {
    let findings = lint(&domain_offers(false), 0);
    assert_eq!(
        places(&findings, "no-link"),
        at(&file_in("api", "test:PayoutTests"), &[6]),
        "{findings:#?}"
    );
}

// behavior-library-areas: Inside a managed folder of the library area such a finding stops the merge
#[test]
fn a_library_offer_in_a_managed_folder_stops_the_merge() {
    let findings = lint(&domain_offers(true), 1);
    let found = of_rule(&findings, OFFERS_ID);
    assert_eq!(found.len(), 1, "{findings:#?}");
    assert_eq!(found[0]["stops_merge"], true, "{findings:#?}");
}

// behavior-library-areas: Outside the managed folders such a finding only warns, and the command ends with status 0
#[test]
fn a_library_offer_outside_the_managed_folders_warns() {
    let findings = lint(&domain_offers(false), 0);
    let found = of_rule(&findings, OFFERS_ID);
    assert_eq!(found.len(), 1, "{findings:#?}");
    assert_eq!(found[0]["stops_merge"], false, "{findings:#?}");
}

// Link rows of a need in a library area

/// The client of `domain`, which is browser code and calls `api`, and the offer that it meets.
const CLIENT: &str = "client-component:PayoutsClient";

fn api_with_offers() -> Area {
    area(
        "api",
        json!({
            "units": units_in("api", &["route:Payouts"]),
            "offers": [offer("api", "route:Payouts", "GET /api/payouts")],
        }),
    )
}

/// A component's area whose one unit references the unit `to` of the area `into`.
fn caller(name: &'static str, into: &str, to: &str) -> Area {
    area(
        name,
        json!({
            "units": units_in(name, &["slice:Run"]),
            "references": [reference_into(name, "slice:Run", into, to)],
        }),
    )
}

fn idle(name: &'static str) -> Area {
    area(name, json!({ "units": units_in(name, &["slice:Idle"]) }))
}

/// Rules that pick the rows of each component as the from end, and one that picks every row.
const BY_COMPONENT: [(&str, &str); 4] = [
    ("any-link", ""),
    ("from-api", "from_component = \"api\""),
    ("from-website", "from_component = \"website\""),
    ("from-worker", "from_component = \"worker\""),
];

fn domain_client(rules: &[(&str, &str)]) -> Area {
    area(
        "domain",
        json!({
            "units": units_in("domain", &[CLIENT]),
            "needs": [need("domain", CLIENT, "api: GET /api/payouts", 8)],
        }),
    )
    .with_rules(rules)
}

fn client_need() -> Vec<(String, u64)> {
    at(&file_in("domain", CLIENT), &[8])
}

/// The rules of `BY_COMPONENT` that report the need of the client are these and no others.
fn expect_from(repo: &Repo, components: &[&str]) {
    let findings = lint(repo, 0);
    let at_each: Vec<(String, u64)> = components.iter().flat_map(|_| client_need()).collect();
    assert_eq!(places(&findings, "any-link"), at_each, "{findings:#?}");
    for component in ["api", "website", "worker"] {
        let expected = if components.contains(&component) {
            client_need()
        } else {
            Vec::new()
        };
        assert_eq!(
            places(&findings, &format!("from-{component}")),
            expected,
            "from {component}: {findings:#?}"
        );
    }
}

// behavior-library-areas: A need in a library area whose unit one component reaches gives one `link` row whose `from_component` is that component
#[test]
fn a_library_need_that_one_component_reaches_is_one_link() {
    let repo = payouts(
        &[API, WEBSITE, WORKER],
        &[
            api_with_offers(),
            idle("website"),
            caller("worker", "domain", CLIENT),
            domain_client(&BY_COMPONENT),
        ],
    );
    expect_from(&repo, &["worker"]);
}

// behavior-library-areas: A need in a library area whose unit two components reach gives two `link` rows, one with each component as `from_component`
#[test]
fn a_library_need_that_two_components_reach_is_two_links() {
    let repo = payouts(
        &[API, WEBSITE, WORKER],
        &[
            api_with_offers(),
            caller("website", "domain", CLIENT),
            caller("worker", "domain", CLIENT),
            domain_client(&BY_COMPONENT),
        ],
    );
    expect_from(&repo, &["website", "worker"]);
}

// behavior-library-areas: A component reaches a need's unit also through units of its own area and of the library that lie between them
#[test]
fn a_component_reaches_a_need_through_units_between() {
    let worker = area(
        "worker",
        json!({
            "units": units_in("worker", &["slice:Run", "shared:Sender"]),
            "references": [
                reference_in("worker", "slice:Run", "shared:Sender"),
                reference_into("worker", "shared:Sender", "domain", "shared:Payments"),
            ],
        }),
    );
    let domain = area(
        "domain",
        json!({
            "units": units_in("domain", &["shared:Payments", CLIENT]),
            "references": [reference_in("domain", "shared:Payments", CLIENT)],
            "needs": [need("domain", CLIENT, "api: GET /api/payouts", 8)],
        }),
    )
    .with_rules(&BY_COMPONENT);
    expect_from(
        &payouts(&[API, WORKER], &[api_with_offers(), worker, domain]),
        &["worker"],
    );
}

// behavior-library-areas: A component reaches a need's unit also through a unit of a second library area
#[test]
fn a_component_reaches_a_need_through_a_second_library() {
    let data = area(
        "data",
        json!({
            "units": units_in("data", &["shared:Ledger"]),
            "references": [reference_into("data", "shared:Ledger", "domain", CLIENT)],
        }),
    );
    let repo = payouts(
        &[API, WORKER],
        &[
            api_with_offers(),
            caller("worker", "data", "shared:Ledger"),
            data,
            domain_client(&BY_COMPONENT),
        ],
    );
    expect_from(&repo, &["worker"]);
}

// behavior-library-areas: The `to_component` of such a row is the component in front of the need's address, as the graph builder gives it
#[test]
fn the_to_end_of_a_library_link_is_the_component_of_the_address() {
    let website = area(
        "website",
        json!({
            "units": units_in("website", &["route:Session"]),
            "offers": [offer("website", "route:Session", "GET /session")],
        }),
    );
    let domain = area(
        "domain",
        json!({
            "units": units_in("domain", &[CLIENT]),
            "needs": [need("domain", CLIENT, "website: GET /session", 8)],
        }),
    )
    .with_rules(&[
        ("to-website", "to_component = \"website\""),
        ("to-worker", "to_component = \"worker\""),
    ]);
    let findings = lint(
        &payouts(
            &[WEBSITE, WORKER],
            &[website, caller("worker", "domain", CLIENT), domain],
        ),
        0,
    );
    assert_eq!(
        places(&findings, "to-website"),
        client_need(),
        "{findings:#?}"
    );
    assert!(of_rule(&findings, "to-worker").is_empty(), "{findings:#?}");
}

// behavior-library-areas: The `from_side` of such a row is the `side` of the kind of the need's unit
#[test]
fn the_from_side_of_a_library_link_is_the_side_of_the_need() {
    let rules = [
        ("from-browser", "from_side = \"browser\""),
        ("from-server", "from_side = \"server\""),
    ];
    let repo = payouts(
        &[API, WEBSITE],
        &[
            api_with_offers(),
            caller("website", "domain", CLIENT),
            domain_client(&rules),
        ],
    );
    let findings = lint(&repo, 0);
    assert_eq!(
        places(&findings, "from-browser"),
        client_need(),
        "{findings:#?}"
    );
    assert!(
        of_rule(&findings, "from-server").is_empty(),
        "{findings:#?}"
    );
}

// behavior-library-areas: A need in a library area whose unit no component reaches gives no `link` row
#[test]
fn a_library_need_that_no_component_reaches_is_no_link() {
    let domain = area(
        "domain",
        json!({
            "units": units_in("domain", &[CLIENT, "shared:Unused"]),
            "needs": [
                need("domain", CLIENT, "api: GET /api/payouts", 8),
                need("domain", "shared:Unused", "api: GET /api/payouts", 8),
            ],
        }),
    )
    .with_rules(&[("any-link", "")]);
    let findings = lint(
        &payouts(
            &[API, WORKER],
            &[
                api_with_offers(),
                caller("worker", "domain", CLIENT),
                domain,
            ],
        ),
        0,
    );
    assert_eq!(
        places(&findings, "any-link"),
        client_need(),
        "{findings:#?}"
    );
}

// behavior-library-areas: A rule over `link` rows with `from_component = "worker"` reports a need in a library area that `worker` reaches
#[test]
fn a_rule_over_the_from_component_reports_a_library_need() {
    let rules = [(
        "worker-calls-no-api",
        "from_component = \"worker\", to_component = \"api\"",
    )];
    let repo = payouts(
        &[API, WORKER],
        &[
            api_with_offers(),
            caller("worker", "domain", CLIENT),
            domain_client(&rules),
        ],
    );
    let findings = lint(&repo, 0);
    assert_eq!(
        places(&findings, "worker-calls-no-api"),
        client_need(),
        "{findings:#?}"
    );
}

// The side of a library link

/// `website`, which declares the sides `browser` and `server`, and `worker`, which declares none,
/// both reach the browser code of `domain`.
fn website_and_worker_reach_the_client() -> Vec<Value> {
    let repo = payouts(
        &[API, WEBSITE, WORKER],
        &[
            api_with_offers(),
            caller("website", "domain", CLIENT),
            caller("worker", "domain", CLIENT),
            domain_client(&[]),
        ],
    );
    lint(&repo, 0)
}

// behavior-library-areas: A `link` row of a need in a library area whose `from_component` does not list its `from_side` in `sides` is a finding with `rule` `a-library-link-end-has-a-declared-side`, at the need's file and line
#[test]
fn a_library_link_with_an_undeclared_side_is_a_finding() {
    let findings = website_and_worker_reach_the_client();
    assert_eq!(places(&findings, SIDE_ID), client_need(), "{findings:#?}");
}

// behavior-library-areas: The message of that finding names the kind of the need's unit and the component
#[test]
fn the_side_finding_names_the_kind_and_the_component() {
    let message = only_message(&website_and_worker_reach_the_client(), SIDE_ID);
    assert!(
        message.contains("client-component") && message.contains("worker"),
        "{message}"
    );
}

// behavior-library-areas: A `link` row whose `from_component` lists its `from_side` gives no such finding
#[test]
fn a_library_link_with_a_declared_side_is_no_finding() {
    let message = only_message(&website_and_worker_reach_the_client(), SIDE_ID);
    assert!(!message.contains("website"), "{message}");
}

// References between areas

/// The unit of `api` that the references of these tests go to.
const LIMITS: &str = "shared:PayoutLimits";

fn api_limits() -> Area {
    area("api", json!({ "units": units_in("api", &[LIMITS]) }))
}

/// `website` references `api`, which is the finding that a test without one of its own holds
/// beside the references that give none.
fn across_components() -> Area {
    caller("website", "api", LIMITS)
}

fn across_components_place() -> Vec<(String, u64)> {
    at(&file_in("website", "slice:Run"), &[7])
}

// behavior-library-areas: A unit of a code role in an area of one component that references a unit in an area of another component is a finding with `rule` `code-references-only-its-own-component-and-libraries`, at the reference's file and line
#[test]
fn a_reference_into_another_component_is_a_finding() {
    let findings = lint(
        &payouts(&[API, WEBSITE], &[api_limits(), across_components()]),
        0,
    );
    assert_eq!(
        places(&findings, REFERENCE_ID),
        across_components_place(),
        "{findings:#?}"
    );
}

// behavior-library-areas: A unit of a code role in a library area that references a unit in an area of a component is a finding with the same `rule`
#[test]
fn a_reference_of_a_library_into_a_component_is_a_finding() {
    let findings = lint(
        &payouts(&[API], &[api_limits(), caller("domain", "api", LIMITS)]),
        0,
    );
    assert_eq!(
        places(&findings, REFERENCE_ID),
        at(&file_in("domain", "slice:Run"), &[7]),
        "{findings:#?}"
    );
}

// behavior-library-areas: A reference from a unit of a library area into another library area gives no such finding
#[test]
fn a_reference_between_libraries_is_no_finding() {
    let data = area(
        "data",
        json!({ "units": units_in("data", &["shared:Ledger"]) }),
    );
    let repo = payouts(
        &[API, WEBSITE],
        &[
            api_limits(),
            across_components(),
            caller("domain", "data", "shared:Ledger"),
            data,
        ],
    );
    let findings = lint(&repo, 0);
    assert_eq!(
        places(&findings, REFERENCE_ID),
        across_components_place(),
        "{findings:#?}"
    );
}

// behavior-library-areas: The message of that finding names the area of the referencing unit, the area of the referenced unit and the referenced unit
#[test]
fn the_reference_finding_names_both_areas_and_the_unit() {
    let domain = area(
        "domain",
        json!({ "units": units_in("domain", &["shared:PayoutSchedule"]) }),
    );
    let repo = payouts(
        &[("api", &["api", "domain"], &[]), WORKER],
        &[
            idle("api"),
            domain,
            caller("worker", "domain", "shared:PayoutSchedule"),
        ],
    );
    let message = only_message(&lint(&repo, 0), REFERENCE_ID);
    for word in ["worker", "domain", "PayoutSchedule"] {
        assert!(message.contains(word), "no {word:?} in {message:?}");
    }
}

// behavior-library-areas: Inside a managed folder such a finding stops the merge, and outside it only warns
#[test]
fn a_reference_finding_stops_the_merge_only_in_a_managed_folder() {
    for (website, status, stops) in [
        (across_components().managed(), 1, true),
        (across_components(), 0, false),
    ] {
        let findings = lint(&payouts(&[API, WEBSITE], &[api_limits(), website]), status);
        let found = of_rule(&findings, REFERENCE_ID);
        assert_eq!(found.len(), 1, "{findings:#?}");
        assert_eq!(found[0]["stops_merge"], stops, "{findings:#?}");
    }
}

// behavior-library-areas: A reference from a unit of the role test or apparatus into an area of another component gives no such finding, also from a library area
#[test]
fn tests_and_apparatus_may_reference_another_component() {
    let testing = |name: &'static str, further: Option<Value>| {
        let mut references = vec![
            reference_into(name, "test:PayoutTests", "api", LIMITS),
            reference_into(name, "harness:Seed", "api", LIMITS),
        ];
        let mut specs = vec!["test:PayoutTests", "harness:Seed"];
        if let Some(reference) = further {
            references.push(reference);
            specs.push("slice:Run");
        }
        area(
            name,
            json!({ "units": units_in(name, &specs), "references": references }),
        )
    };
    let website = testing(
        "website",
        Some(reference_into("website", "slice:Run", "api", LIMITS)),
    );
    let findings = lint(
        &payouts(
            &[API, WEBSITE],
            &[api_limits(), website, testing("domain", None)],
        ),
        0,
    );
    assert_eq!(
        places(&findings, REFERENCE_ID),
        across_components_place(),
        "{findings:#?}"
    );
}

// behavior-library-areas: A reference between two areas of one component gives no such finding
#[test]
fn a_reference_between_areas_of_one_component_is_no_finding() {
    let repo = payouts(
        &[("api", &["api", "jobs"], &[]), WEBSITE],
        &[
            api_limits(),
            caller("jobs", "api", LIMITS),
            across_components(),
        ],
    );
    let findings = lint(&repo, 0);
    assert_eq!(
        places(&findings, REFERENCE_ID),
        across_components_place(),
        "{findings:#?}"
    );
}

// behavior-library-areas: A reference from an area of a component into a library area gives no such finding
#[test]
fn a_reference_into_a_library_is_no_finding() {
    let domain = area(
        "domain",
        json!({ "units": units_in("domain", &["shared:PayoutSchedule"]) }),
    );
    let repo = payouts(
        &[API, WEBSITE, WORKER],
        &[
            api_limits(),
            across_components(),
            caller("worker", "domain", "shared:PayoutSchedule"),
            domain,
        ],
    );
    let findings = lint(&repo, 0);
    assert_eq!(
        places(&findings, REFERENCE_ID),
        across_components_place(),
        "{findings:#?}"
    );
}

// behavior-library-areas: A reference into a file of a component's area that no graph covers gives no such finding
#[test]
fn a_reference_into_a_file_of_no_unit_is_no_finding() {
    let worker = area(
        "worker",
        json!({
            "units": units_in("worker", &["slice:Run"]),
            "references": [reference_to_file("worker", "slice:Run", "api/unread/Generated.txt")],
        }),
    );
    let findings = lint(
        &payouts(
            &[API, WEBSITE, WORKER],
            &[api_limits(), across_components(), worker],
        ),
        0,
    );
    assert_eq!(
        places(&findings, REFERENCE_ID),
        across_components_place(),
        "{findings:#?}"
    );
}

// behavior-library-areas: An implementation of an interface of a component's area gives no such finding
#[test]
fn an_implementation_of_an_interface_of_another_component_is_no_finding() {
    let worker = area(
        "worker",
        json!({
            "units": units_in("worker", &["shared:Cutoff"]),
            "implementations": [{ "unit": "Cutoff", "interface_file": file_in("api", LIMITS), "interface_line": 6,
                "interface_type": "Payouts.IPayoutLimits", "members": ["Run"], "file": file_in("worker", "shared:Cutoff"), "line": 6 }],
        }),
    );
    let findings = lint(
        &payouts(
            &[API, WEBSITE, WORKER],
            &[api_limits(), across_components(), worker],
        ),
        0,
    );
    assert_eq!(
        places(&findings, REFERENCE_ID),
        across_components_place(),
        "{findings:#?}"
    );
}
