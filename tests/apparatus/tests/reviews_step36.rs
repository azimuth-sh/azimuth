//! Step 36 of docs/increments/alpha-14-reviews.md: owned code and the watched parts with a
//! structure profile. The builder is `test-graph-builder`, which prints the document a test wrote.
//! The examples are the invented payouts product.
//!
//! `review-brief-1` gives owned code, resources and measuring apparatus as `units`, each with
//! `area`, `unit` and `files`. The list does not say whether `unit` holds the kind too, so the tests
//! compare the last word of it, which is the name of the unit. It does not give the form of one row
//! of a fact search either, so the tests look for the values of the columns in the row as JSON.

use std::collections::{BTreeMap, BTreeSet};

use azimuth_tests::*;
use serde_json::Value;

const APPROVAL: &str = "payout-is-approved-only-by-finance";
const LISTING: &str = "payouts-are-listed";
const APPROVAL_CHECK: &str = "finance-approval-is-accepted";
const LISTING_CHECK: &str = "payout-appears-in-the-list";
const APPROVAL_TEST: &str = "ApproveTests";
const LISTING_TEST: &str = "ListTests";

const API_PROFILE: &str = "azimuth/structure/api.toml";

/// Each kind with its folder, its role and what else its table holds.
const KINDS: [(&str, &str, &str, &str); 14] = [
    ("slice", "Payouts", "operation", ""),
    ("page", "Pages", "operation", ""),
    ("policy", "Policies", "private", ""),
    ("entity", "Domain", "private", ""),
    ("shared", "Shared", "shared", ""),
    ("configuration", "Configurations", "shared", "reached_with = \"T\"\n"),
    ("start-up", "Root", "global", ""),
    ("setup", "Setup", "setup", ""),
    ("job", "Jobs", "operation", ""),
    ("helper", "Helpers", "private", ""),
    ("test", "tests", "test", ""),
    ("builder", "builders", "apparatus", ""),
    ("stand-in", "stand_ins", "apparatus", "measuring = true\n"),
    ("settings", "Settings", "other", ""),
];

fn kind_of(spec: &str) -> (&'static str, &'static str, &'static str) {
    let kind = spec.split_once(':').expect("kind:Name").0;
    let (name, folder, role, _) = KINDS.iter().find(|(known, ..)| *known == kind).unwrap_or_else(|| panic!("no kind `{kind}`"));
    (name, folder, role)
}

fn name_of(spec: &str) -> &str {
    spec.split_once(':').expect("kind:Name").1
}

/// The file of a unit, given as `kind:Name`, under the mount of its area.
fn file_of(area: &str, spec: &str) -> String {
    format!("{area}/{}/{}.txt", kind_of(spec).1, name_of(spec))
}

fn nine_lines(name: &str) -> String {
    (1..=9).map(|line| format!("{name}, line {line}\n")).collect()
}

struct Area {
    name: &'static str,
    /// Whether a component of the area's name lists it. Without one it is a library area.
    component: bool,
    /// What the `[[area]]` of the project file holds besides name and repository.
    entry: &'static str,
    units: Vec<Value>,
    references: Vec<Value>,
    implementations: Vec<Value>,
    needs: Vec<Value>,
    offers: Vec<Value>,
    facts: BTreeMap<String, Vec<Value>>,
    /// Further tables of the structure profile.
    further: String,
    fails: bool,
}

struct World {
    areas: Vec<Area>,
    /// Areas with no structure profile and no mount, such as a database.
    external: Vec<&'static str>,
    /// The lines of the entry of each Requirement.
    approval: Vec<String>,
    listing: Vec<String>,
    /// What the test of each Requirement's Check references, as `kind:Name` of `api`.
    approval_uses: Vec<&'static str>,
    listing_uses: Vec<&'static str>,
}

fn area(name: &'static str, component: bool) -> Area {
    Area {
        name,
        component,
        entry: "",
        units: Vec::new(),
        references: Vec::new(),
        implementations: Vec::new(),
        needs: Vec::new(),
        offers: Vec::new(),
        facts: BTreeMap::new(),
        further: String::new(),
        fails: false,
    }
}

impl World {
    /// The component `api` with no code yet.
    fn new() -> World {
        World {
            areas: vec![area("api", true)],
            external: Vec::new(),
            approval: Vec::new(),
            listing: Vec::new(),
            approval_uses: Vec::new(),
            listing_uses: Vec::new(),
        }
    }

    /// `api` with the slice `ApprovePayout`, which the entry of the approval names.
    fn approval() -> World {
        let mut world = World::new();
        world.unit("api", "slice:ApprovePayout");
        world.root("Unit: slice ApprovePayout, in api");
        world
    }

    fn area(&mut self, name: &str) -> &mut Area {
        self.areas.iter_mut().find(|area| area.name == name).unwrap_or_else(|| panic!("no area `{name}`"))
    }

    fn add_area(&mut self, name: &'static str, component: bool) {
        self.areas.push(area(name, component));
    }

    fn root(&mut self, line: &str) {
        self.approval.push(line.to_string());
    }

    fn unit(&mut self, area: &str, spec: &str) {
        let file = file_of(area, spec);
        self.unit_in(area, spec, &[(&file, 1, 9)]);
    }

    fn unit_in(&mut self, area: &str, spec: &str, files: &[(&str, u64, u64)]) {
        let files: Vec<Value> = files
            .iter()
            .map(|(file, first, last)| json!({ "file": file, "first_line": first, "last_line": last }))
            .collect();
        let unit = json!({ "name": name_of(spec), "kind": kind_of(spec).0, "role": kind_of(spec).2, "files": files });
        self.area(area).units.push(unit);
    }

    /// A reference between two units of one area.
    fn refer(&mut self, area: &str, from: &str, to: &str) {
        self.refer_member(area, from, to, "Run");
    }

    fn refer_member(&mut self, area: &str, from: &str, to: &str, member: &str) {
        let reference = json!({ "from": name_of(from), "to": name_of(to), "member": member, "file": file_of(area, from), "line": 2 });
        self.area(area).references.push(reference);
    }

    /// A reference into another area, which names the place where the used code is declared.
    fn refer_across(&mut self, area: &str, from: &str, to_file: &str, to_line: u64) {
        let reference = json!({ "from": name_of(from), "to_file": to_file, "to_line": to_line, "member": "Run",
            "file": file_of(area, from), "line": 2 });
        self.area(area).references.push(reference);
    }

    fn fact(&mut self, area: &str, name: &str, unit: &str, line: u64, columns: Value) {
        let row = json!({ "unit": name_of(unit), "file": file_of(area, unit), "line": line, "columns": columns });
        self.area(area).facts.entry(name.to_string()).or_default().push(row);
    }

    fn edge(&mut self, area: &str, unit: &str, kind: &str, name: &str, edge: &str) {
        self.fact(area, "resource", unit, 2, json!({ "kind": kind, "name": name, "edge": edge }));
    }

    /// The document of one area. The tests of the two Checks stand in `api`.
    fn document(&self, name: &str) -> Value {
        let area = self.areas.iter().find(|area| area.name == name).expect("the area");
        let mut units = area.units.clone();
        let mut references = area.references.clone();
        let mut tests = Vec::new();
        if name == "api" {
            for (test, uses) in [(APPROVAL_TEST, &self.approval_uses), (LISTING_TEST, &self.listing_uses)] {
                let file = format!("api/tests/{test}.txt");
                units.push(json!({ "name": test, "kind": "test", "role": "test",
                    "files": [{ "file": file, "first_line": 1, "last_line": 3 }] }));
                let mut own = Vec::new();
                for spec in uses {
                    own.push(json!({ "to": name_of(spec), "member": "Run" }));
                    references.push(json!({ "from": test, "to": name_of(spec), "member": "Run", "file": file, "line": 2 }));
                }
                tests.push(json!({ "unit": test, "file": file, "first_line": 1, "last_line": 3,
                    "references": own, "needs": [], "unread": [] }));
            }
        }
        let mut document = graph_document(json!({
            "units": units,
            "references": references,
            "implementations": area.implementations,
            "needs": area.needs,
            "offers": area.offers,
            "tests": tests,
        }));
        if !area.facts.is_empty() {
            document["facts"] = json!(area.facts);
        }
        document
    }

    /// Writes the document of each area, and the file of each unit that is not there yet.
    fn write_graphs(&self, repo: &Repo) {
        for area in &self.areas {
            for unit in &area.units {
                for held in unit["files"].as_array().into_iter().flatten() {
                    let file = held["file"].as_str().expect("the file of a unit");
                    if !repo.path(file).exists() {
                        repo.write(file, &nine_lines(file));
                    }
                }
            }
            repo.write_graph(&format!("{}.json", area.name), &self.document(area.name));
        }
    }

    fn repo(&self) -> Repo {
        let repo = Repo::in_new_folder("payouts", "main");
        let mut project = format!("cli = \"{}\"\n\n[[repository]]\nname = \"payouts\"\ntarget = \"main\"\n", cli_version());
        let mut repository = "model_repository = \"payouts\"\nname = \"payouts\"\n".to_string();
        project.push_str("\n[[area]]\nname = \"model\"\nrepository = \"payouts\"\n");
        repository.push_str("\n[[area]]\nname = \"model\"\nmounts = [\"azimuth\"]\n");
        for area in &self.areas {
            let name = area.name;
            project.push_str(&format!("\n[[area]]\nname = \"{name}\"\nrepository = \"payouts\"\n{}", area.entry));
            if area.component {
                project.push_str(&format!("\n[[component]]\nname = \"{name}\"\nareas = [\"{name}\"]\n"));
            }
            repository.push_str(&format!("\n[[area]]\nname = \"{name}\"\nmounts = [\"{name}\"]\nprofile = \"azimuth/structure/{name}.toml\"\n"));
            let graph = repo.beside(&format!("{name}.json"));
            let mut arguments = format!("--document {}", graph.display());
            if area.fails {
                arguments.push_str(" --fail broken");
            }
            let kinds: String = KINDS
                .iter()
                .map(|(kind, folder, role, more)| {
                    format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"**/{folder}/{{Name}}.txt\" }}\nunit_name = \"{{Name}}\"\n{more}")
                })
                .collect();
            repo.write(
                &format!("azimuth/structure/{name}.toml"),
                &format!("managed = [\"{name}\"]\n\n{}{kinds}{}", graph_builder_table(&arguments), area.further),
            );
            repo.write(&format!("{name}/readme.txt"), "the code of the area\n");
        }
        for name in &self.external {
            project.push_str(&format!("\n[[area]]\nname = \"{name}\"\nrepository = \"payouts\"\n"));
            repository.push_str(&format!("\n[[area]]\nname = \"{name}\"\nmounts = []\n"));
        }
        project.push_str("\n[[suite]]\nname = \"api-tests\"\nabout = \"The API from its build, on a real Postgres.\"\narea = \"api\"\npath = \"api/tests\"\nadapter = \"text-suite-adapter\"\nmarker = \"# Check: <id>\"\nneeds = []\nstarts = [\"api\"]\n");
        let mut intent = "# Payouts\n\nPayouts sends money to partners.\n".to_string();
        let mut verification = String::new();
        let mut realization = String::new();
        for (requirement, check, test, lines) in [
            (APPROVAL, APPROVAL_CHECK, APPROVAL_TEST, &self.approval),
            (LISTING, LISTING_CHECK, LISTING_TEST, &self.listing),
        ] {
            intent.push_str(&format!("\n### Requirement: {requirement}\nThe promise of {requirement}.\nReason: a partner relies on it.\n\n#### Scenario: {check}\nA payout is asked for.\n"));
            verification.push_str(&format!("### Requirement: {requirement}\nReview: required\n\n#### Scenario: {check}\n- Check: {check}\n  Suite: api-tests\n  Through the API, the payout is handled.\n\n"));
            realization.push_str(&format!("### Requirement: {requirement}\n"));
            for line in lines {
                realization.push_str(&format!("{line}\n"));
            }
            realization.push('\n');
            repo.write(&format!("api/tests/{test}.txt"), &format!("test: {test}\n# Check: {check}\noutcome: passed\n"));
        }
        repo.write("azimuth/capabilities/payouts/intent.md", &intent);
        repo.write("azimuth/capabilities/payouts/verification.md", &verification);
        repo.write("azimuth/capabilities/payouts/realization.md", &realization);
        repo.write(PROJECT_FILE, &project);
        repo.write(REPOSITORY_FILE, &repository);
        repo.write(".azimuth/.gitignore", "*\n");
        self.write_graphs(&repo);
        repo.commit_all("the payouts product");
        repo
    }
}

fn brief_of(repo: &Repo, requirement: &str) -> Value {
    let output = repo.azimuth(&["review", "brief", requirement, "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(document["format"], "review-brief-1", "{document:#}");
    document
}

fn brief(repo: &Repo) -> Value {
    brief_of(repo, APPROVAL)
}

fn part<'a>(document: &'a Value, name: &str) -> &'a Value {
    document["watches"]
        .as_array()
        .and_then(|parts| parts.iter().find(|entry| entry["part"] == name))
        .unwrap_or_else(|| panic!("no part `{name}`: {document:#}"))
}

/// The units of one part, each as `area:Name` with its files.
fn units_of(document: &Value, name: &str) -> BTreeMap<String, BTreeSet<String>> {
    part(document, name)["units"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|entry| {
            let area = entry["area"].as_str().unwrap_or_else(|| panic!("a unit has an area: {document:#}"));
            let unit = entry["unit"].as_str().unwrap_or_else(|| panic!("a unit has a name: {document:#}"));
            let unit = unit.rsplit(' ').next().unwrap_or(unit);
            assert!(entry["files"].is_array(), "a unit has files: {document:#}");
            (format!("{area}:{unit}"), strings_of(&entry["files"]).into_iter().collect())
        })
        .collect()
}

#[track_caller]
fn assert_units(document: &Value, name: &str, expected: &[&str]) {
    let found: BTreeSet<String> = units_of(document, name).into_keys().collect();
    assert_eq!(found, set_of(expected), "part `{name}`: {document:#}");
}

#[track_caller]
fn assert_owned(world: &World, expected: &[&str]) {
    assert_units(&brief(&world.repo()), "owned", expected);
}

fn read_files(document: &Value) -> BTreeSet<String> {
    document["read"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry["file"].as_str())
        .map(str::to_string)
        .collect()
}

// Owned code

// behavior-alpha-14-reviews: With a structure profile, the brief lists under owned code the unit that a `Unit:` line names, with its files
#[test]
fn the_unit_that_a_line_names_is_owned_with_its_files() {
    let mut world = World::approval();
    world.unit("api", "slice:RefundPayout");
    let repo = world.repo();
    let document = brief(&repo);
    assert_units(&document, "owned", &["api:ApprovePayout"]);
    assert_eq!(units_of(&document, "owned")["api:ApprovePayout"], set_of(&["api/Payouts/ApprovePayout.txt"]), "{document:#}");
    let read = read_files(&document);
    assert!(read.contains("api/Payouts/ApprovePayout.txt"), "{document:#}");
    assert!(!read.contains("api/Payouts/RefundPayout.txt"), "{document:#}");
    let text = repo.azimuth(&["review", "brief", APPROVAL]);
    text.expect_status(0);
    let owned = text.stdout.lines().find(|line| line.contains("owned code")).unwrap_or_else(|| panic!("no owned code:\n{}", text.stdout));
    assert!(owned.contains("Payouts/ApprovePayout.txt"), "{}", text.stdout);
    assert!(!text.stdout.contains("RefundPayout"), "{}", text.stdout);
}

// behavior-alpha-14-reviews: A `Unit:` line that names a global unit puts that unit into no owned code
#[test]
fn a_global_unit_that_a_line_names_is_not_owned() {
    let mut world = World::approval();
    world.unit("api", "start-up:Clock");
    world.unit("api", "policy:ClockFormat");
    world.refer("api", "start-up:Clock", "policy:ClockFormat");
    world.root("Unit: start-up Clock, in api");
    let document = brief(&world.repo());
    assert_units(&document, "owned", &["api:ApprovePayout"]);
    assert!(!read_files(&document).contains("api/Root/Clock.txt"), "{document:#}");
}

// behavior-alpha-14-reviews: A private unit that an owned unit references joins the owned code
#[test]
fn a_private_unit_that_an_owned_unit_references_joins() {
    let mut world = World::approval();
    world.unit("api", "policy:ApprovalPolicy");
    world.unit("api", "policy:RefundPolicy");
    world.refer("api", "slice:ApprovePayout", "policy:ApprovalPolicy");
    assert_owned(&world, &["api:ApprovePayout", "api:ApprovalPolicy"]);
}

// behavior-alpha-14-reviews: A private unit that the joined private unit references joins too
#[test]
fn a_private_unit_behind_a_private_unit_joins_too() {
    let mut world = World::approval();
    for spec in ["policy:ApprovalPolicy", "policy:Roles", "policy:RoleNames"] {
        world.unit("api", spec);
    }
    world.refer("api", "slice:ApprovePayout", "policy:ApprovalPolicy");
    world.refer("api", "policy:ApprovalPolicy", "policy:Roles");
    world.refer("api", "policy:Roles", "policy:RoleNames");
    assert_owned(&world, &["api:ApprovePayout", "api:ApprovalPolicy", "api:Roles", "api:RoleNames"]);
}

// behavior-alpha-14-reviews: A shared unit that an owned unit references stays out of the owned code, and nothing that only it references joins
#[test]
fn owned_code_stops_at_a_shared_unit() {
    let mut world = World::approval();
    for spec in ["policy:ApprovalPolicy", "shared:Money", "policy:Rounding"] {
        world.unit("api", spec);
    }
    world.refer("api", "slice:ApprovePayout", "policy:ApprovalPolicy");
    world.refer("api", "slice:ApprovePayout", "shared:Money");
    world.refer("api", "shared:Money", "policy:Rounding");
    assert_owned(&world, &["api:ApprovePayout", "api:ApprovalPolicy"]);
}

// behavior-alpha-14-reviews: A global unit that an owned unit references stays out of the owned code
#[test]
fn a_global_unit_that_an_owned_unit_references_stays_out() {
    let mut world = World::approval();
    for spec in ["policy:ApprovalPolicy", "start-up:Clock", "policy:ClockFormat"] {
        world.unit("api", spec);
    }
    world.refer("api", "slice:ApprovePayout", "policy:ApprovalPolicy");
    world.refer("api", "slice:ApprovePayout", "start-up:Clock");
    world.refer("api", "start-up:Clock", "policy:ClockFormat");
    assert_owned(&world, &["api:ApprovePayout", "api:ApprovalPolicy"]);
}

/// `ApprovePayout` references the slice `GetPayout`, which references a private response type.
fn approval_that_references_an_operation() -> World {
    let mut world = World::approval();
    for spec in ["policy:ApprovalPolicy", "slice:GetPayout", "policy:PayoutView"] {
        world.unit("api", spec);
    }
    world.refer("api", "slice:ApprovePayout", "policy:ApprovalPolicy");
    world.refer("api", "slice:ApprovePayout", "slice:GetPayout");
    world.refer("api", "slice:GetPayout", "policy:PayoutView");
    world
}

// behavior-alpha-14-reviews: An operation that an owned unit references stays out of the owned code
#[test]
fn an_operation_that_an_owned_unit_references_stays_out() {
    let world = approval_that_references_an_operation();
    assert_owned(&world, &["api:ApprovePayout", "api:ApprovalPolicy"]);
}

// behavior-alpha-14-reviews: An operation that a `Unit:` line names is owned
#[test]
fn an_operation_that_a_line_names_is_owned() {
    let mut world = approval_that_references_an_operation();
    world.root("Unit: slice GetPayout, in api");
    assert_owned(&world, &["api:ApprovePayout", "api:ApprovalPolicy", "api:GetPayout", "api:PayoutView"]);
}

// behavior-alpha-14-reviews: A private implementation of an interface member that an owned unit calls joins the owned code
#[test]
fn an_implementation_of_a_called_interface_member_joins() {
    let mut world = World::approval();
    for spec in ["policy:PayoutStore", "policy:PgPayoutStore", "policy:MailNotifier", "policy:Notifier"] {
        world.unit("api", spec);
    }
    world.refer_member("api", "slice:ApprovePayout", "policy:PayoutStore", "Approve");
    for (unit, interface) in [("PgPayoutStore", "PayoutStore"), ("MailNotifier", "Notifier")] {
        world.area("api").implementations.push(json!({ "unit": unit, "interface": interface,
            "interface_type": format!("Payouts.I{interface}"), "members": ["Approve"],
            "file": format!("api/Policies/{unit}.txt"), "line": 3 }));
    }
    assert_owned(&world, &["api:ApprovePayout", "api:PayoutStore", "api:PgPayoutStore"]);
}

// behavior-alpha-14-reviews: A private unit that two Requirements' roots reach is in the owned code of both
#[test]
fn a_private_unit_of_two_requirements_is_owned_by_both() {
    let mut world = World::approval();
    world.unit("api", "slice:ListPayouts");
    world.unit("api", "policy:ApprovalPolicy");
    world.listing.push("Unit: slice ListPayouts, in api".to_string());
    world.refer("api", "slice:ApprovePayout", "policy:ApprovalPolicy");
    world.refer("api", "slice:ListPayouts", "policy:ApprovalPolicy");
    let repo = world.repo();
    assert_units(&brief_of(&repo, APPROVAL), "owned", &["api:ApprovePayout", "api:ApprovalPolicy"]);
    assert_units(&brief_of(&repo, LISTING), "owned", &["api:ListPayouts", "api:ApprovalPolicy"]);
}

// behavior-alpha-14-reviews: A private unit of a library area that an owned unit references joins the owned code
#[test]
fn a_private_unit_of_a_library_area_joins() {
    let mut world = World::approval();
    world.add_area("domain", false);
    world.unit("domain", "entity:PayoutCalendar");
    world.unit("domain", "policy:Holidays");
    world.unit("domain", "shared:Currency");
    world.refer("domain", "entity:PayoutCalendar", "policy:Holidays");
    world.refer_across("api", "slice:ApprovePayout", "domain/Domain/PayoutCalendar.txt", 2);
    world.refer_across("api", "slice:ApprovePayout", "domain/Shared/Currency.txt", 2);
    assert_owned(&world, &["api:ApprovePayout", "domain:PayoutCalendar", "domain:Holidays"]);
}

// behavior-alpha-14-reviews: A reference with `to_file` and `to_line` into a library area brings the private unit that holds that line into the owned code
#[test]
fn the_unit_that_holds_the_referenced_line_joins() {
    let mut world = World::approval();
    world.add_area("domain", false);
    let file = "domain/Domain/Schedules.txt";
    world.unit_in("domain", "entity:PayoutSchedule", &[(file, 1, 4)]);
    world.unit_in("domain", "entity:RefundSchedule", &[(file, 5, 9)]);
    world.refer_across("api", "slice:ApprovePayout", file, 6);
    let document = brief(&world.repo());
    assert_units(&document, "owned", &["api:ApprovePayout", "domain:RefundSchedule"]);
    assert_eq!(units_of(&document, "owned")["domain:RefundSchedule"], set_of(&[file]), "{document:#}");
}

// behavior-alpha-14-reviews: A private unit in an area of another component that an owned unit references joins the owned code
#[test]
fn a_private_unit_of_another_component_joins() {
    let mut world = World::approval();
    world.add_area("worker", true);
    world.unit("worker", "policy:SendWindow");
    world.unit("worker", "policy:RetryRule");
    world.refer_across("api", "slice:ApprovePayout", "worker/Policies/SendWindow.txt", 2);
    assert_owned(&world, &["api:ApprovePayout", "worker:SendWindow"]);
}

// behavior-alpha-14-reviews: The slice that offers a route a page calls does not join the page's owned code through the link
#[test]
fn a_link_brings_no_slice_into_owned_code() {
    let mut world = World::new();
    world.add_area("website", true);
    world.unit("website", "page:PayoutPage");
    world.unit("website", "policy:PayoutLabels");
    world.refer("website", "page:PayoutPage", "policy:PayoutLabels");
    world.unit("api", "slice:GetPayout");
    world.unit("api", "policy:PayoutView");
    world.refer("api", "slice:GetPayout", "policy:PayoutView");
    world.area("website").needs.push(json!({ "unit": "PayoutPage", "kind": "route", "address": "api: GET /api/payouts/{id}",
        "file": "website/Pages/PayoutPage.txt", "line": 2 }));
    world.area("api").offers.push(json!({ "unit": "GetPayout", "kind": "route", "address": "GET /api/payouts/{id}",
        "file": "api/Payouts/GetPayout.txt", "line": 2 }));
    world.root("Unit: page PayoutPage, in website");
    assert_owned(&world, &["website:PayoutPage", "website:PayoutLabels"]);
}

// behavior-alpha-14-reviews: A shared EF configuration that a root's entity reaches stays out of the owned code
#[test]
fn a_shared_configuration_of_a_named_entity_stays_out() {
    let mut world = World::approval();
    world.unit("api", "entity:Payout");
    world.unit("api", "configuration:PayoutConfiguration");
    world.unit("api", "policy:MoneyColumn");
    let configuration = world.area("api").units.iter_mut().find(|unit| unit["name"] == "PayoutConfiguration").expect("the configuration");
    configuration["reached_with"] = json!(["Payout"]);
    world.refer("api", "configuration:PayoutConfiguration", "policy:MoneyColumn");
    world.root("Unit: entity Payout, in api");
    assert_owned(&world, &["api:ApprovePayout", "api:Payout"]);
}

// behavior-alpha-14-reviews: A unit that is a part of a file puts the whole file into the owned files
#[test]
fn a_part_of_a_file_puts_the_whole_file_into_owned_code() {
    let mut world = World::new();
    let file = "api/Payouts/Decisions.txt";
    world.unit_in("api", "slice:ApprovePayout", &[(file, 5, 6)]);
    world.unit_in("api", "slice:RejectPayout", &[(file, 7, 9)]);
    world.root("Unit: slice ApprovePayout, in api");
    let document = brief(&world.repo());
    assert_units(&document, "owned", &["api:ApprovePayout"]);
    assert_eq!(units_of(&document, "owned")["api:ApprovePayout"], set_of(&[file]), "{document:#}");
    assert!(read_files(&document).contains(file), "{document:#}");
}

// behavior-alpha-14-reviews: A unit of several files puts each of its files into the owned files
#[test]
fn a_unit_of_several_files_puts_each_into_owned_code() {
    let mut world = World::new();
    let files = ["api/Payouts/ApprovePayout.txt", "api/Payouts/ApprovePayout.Log.txt"];
    world.unit_in("api", "slice:ApprovePayout", &[(files[0], 1, 9), (files[1], 1, 9)]);
    world.root("Unit: slice ApprovePayout, in api");
    let document = brief(&world.repo());
    assert_units(&document, "owned", &["api:ApprovePayout"]);
    assert_eq!(units_of(&document, "owned")["api:ApprovePayout"], set_of(&files), "{document:#}");
    for file in files {
        assert!(read_files(&document).contains(file), "{document:#}");
    }
}

/// `api` with two slices and a policy that nothing references, and the entry `Kind: slice`.
fn every_slice() -> World {
    let mut world = World::new();
    world.unit("api", "slice:ApprovePayout");
    world.unit("api", "slice:RefundPayout");
    world.unit("api", "policy:ApprovalPolicy");
    world.root("Kind: slice, in api");
    world
}

// behavior-alpha-14-reviews: A `Kind:` line puts every unit of the kind into the owned code
#[test]
fn a_kind_line_owns_every_unit_of_the_kind() {
    assert_owned(&every_slice(), &["api:ApprovePayout", "api:RefundPayout"]);
}

// behavior-alpha-14-reviews: A unit of the kind added after an earlier brief is in the owned code of the next brief
#[test]
fn a_unit_added_to_the_kind_is_owned_by_the_next_brief() {
    let mut world = every_slice();
    let repo = world.repo();
    assert_units(&brief(&repo), "owned", &["api:ApprovePayout", "api:RefundPayout"]);
    world.unit("api", "slice:CancelPayout");
    world.write_graphs(&repo);
    repo.commit_all("a slice that cancels a payout");
    assert_units(&brief(&repo), "owned", &["api:ApprovePayout", "api:RefundPayout", "api:CancelPayout"]);
}

// behavior-alpha-14-reviews: Roots in two areas are resolved, each by the structure profile of its own area
#[test]
fn roots_of_two_areas_are_resolved_by_their_own_profiles() {
    let mut world = World::new();
    world.add_area("website", true);
    world.unit("api", "slice:Approval");
    world.unit("website", "page:Approval");
    world.unit("website", "policy:ApprovalLabels");
    world.refer("website", "page:Approval", "policy:ApprovalLabels");
    world.root("Unit: slice Approval, in api");
    world.root("Unit: page Approval, in website");
    let document = brief(&world.repo());
    assert_units(&document, "owned", &["api:Approval", "website:Approval", "website:ApprovalLabels"]);
    let owned = units_of(&document, "owned");
    assert_eq!(owned["api:Approval"], set_of(&["api/Payouts/Approval.txt"]), "{document:#}");
    assert_eq!(owned["website:Approval"], set_of(&["website/Pages/Approval.txt"]), "{document:#}");
}

// Setup groups

// behavior-alpha-14-reviews: A setup group whose setup registers an owned unit joins the owned code
#[test]
fn a_setup_that_registers_an_owned_unit_joins() {
    let mut world = World::approval();
    for spec in ["policy:PayoutService", "setup:PayoutsSetup", "setup:RefundsSetup", "policy:RefundService"] {
        world.unit("api", spec);
    }
    world.refer("api", "slice:ApprovePayout", "policy:PayoutService");
    world.refer("api", "setup:PayoutsSetup", "policy:PayoutService");
    world.refer("api", "setup:RefundsSetup", "policy:RefundService");
    assert_owned(&world, &["api:ApprovePayout", "api:PayoutService", "api:PayoutsSetup"]);
}

// behavior-alpha-14-reviews: A setup group whose setup lists an owned unit as a start task joins the owned code
#[test]
fn a_setup_that_lists_an_owned_start_task_joins() {
    let mut world = World::approval();
    for spec in ["setup:PayoutsSetup", "setup:LimitLoader", "setup:RefundsSetup", "setup:RefundSeeder"] {
        world.unit("api", spec);
    }
    world.refer("api", "setup:PayoutsSetup", "setup:LimitLoader");
    world.refer("api", "setup:RefundsSetup", "setup:RefundSeeder");
    world.root("Unit: setup LimitLoader, in api");
    assert_owned(&world, &["api:ApprovePayout", "api:LimitLoader", "api:PayoutsSetup"]);
}

// behavior-alpha-14-reviews: A setup group whose start task only calls owned code stays out of the owned code
#[test]
fn a_setup_whose_start_task_only_calls_owned_code_stays_out() {
    let mut world = World::approval();
    for spec in ["policy:PayoutLimits", "setup:PayoutsSetup", "setup:ApprovalsSetup", "setup:ApprovalsWarmup"] {
        world.unit("api", spec);
    }
    world.refer("api", "slice:ApprovePayout", "policy:PayoutLimits");
    world.refer("api", "setup:PayoutsSetup", "policy:PayoutLimits");
    world.refer("api", "setup:ApprovalsSetup", "setup:ApprovalsWarmup");
    world.refer("api", "setup:ApprovalsWarmup", "policy:PayoutLimits");
    assert_owned(&world, &["api:ApprovePayout", "api:PayoutLimits", "api:PayoutsSetup"]);
}

// Measuring apparatus

/// The test of the approval uses a builder of payouts, which uses the stand-in of the bank. The
/// test of the list uses a stand-in of its own, and no test uses a third.
fn apparatus() -> World {
    let mut world = World::approval();
    for spec in ["builder:PayoutBuilder", "stand-in:BankStandIn", "stand-in:MailStandIn", "stand-in:UnusedStandIn"] {
        world.unit("api", spec);
    }
    world.refer("api", "builder:PayoutBuilder", "stand-in:BankStandIn");
    world.approval_uses = vec!["builder:PayoutBuilder"];
    world.listing_uses = vec!["stand-in:MailStandIn"];
    world
}

// behavior-alpha-14-reviews: The brief lists the apparatus with `measuring = true` that the tests of the Requirement's Checks reach
#[test]
fn the_measuring_apparatus_that_the_tests_reach_is_watched() {
    let repo = apparatus().repo();
    let document = brief(&repo);
    let measuring = units_of(&document, "measuring");
    let file = "api/stand_ins/BankStandIn.txt";
    assert_eq!(measuring.get("api:BankStandIn"), Some(&set_of(&[file])), "{document:#}");
    assert!(read_files(&document).contains(file), "{document:#}");
}

// behavior-alpha-14-reviews: Apparatus with `measuring = true` that no test of the Requirement's Checks reaches is not among the watched parts
#[test]
fn measuring_apparatus_of_no_test_of_the_requirement_is_not_watched() {
    let repo = apparatus().repo();
    let document = brief(&repo);
    assert_units(&document, "measuring", &["api:BankStandIn"]);
    for file in ["api/stand_ins/MailStandIn.txt", "api/stand_ins/UnusedStandIn.txt"] {
        assert!(!read_files(&document).contains(file), "{document:#}");
    }
    assert_units(&brief_of(&repo, LISTING), "measuring", &["api:MailStandIn"]);
}

// behavior-alpha-14-reviews: Apparatus without `measuring = true` is not among the watched parts
#[test]
fn apparatus_that_does_not_measure_is_not_watched() {
    let document = brief(&apparatus().repo());
    assert_units(&document, "measuring", &["api:BankStandIn"]);
    assert_units(&document, "owned", &["api:ApprovePayout"]);
    assert!(!read_files(&document).contains("api/builders/PayoutBuilder.txt"), "{document:#}");
}

// Searches and resources

// behavior-alpha-14-reviews: For a `Search: fact <name>` line the brief lists the rows of the declared fact with their columns and without their line numbers
#[test]
fn a_fact_search_lists_the_rows_without_their_lines() {
    let mut world = World::approval();
    world.unit("api", "start-up:Program");
    world.area("api").further = "\n[[fact]]\nname = \"pipeline_step\"\nselect = [{ call = { method = [\"Use\"] } }]\ncolumns = { step = \"argument_text:0\", position = \"argument_text:1\" }\n\n[[fact]]\nname = \"registration\"\nselect = [{ call = { method = [\"Add\"] } }]\ncolumns = { package = \"argument_text:0\" }\n".to_string();
    world.fact("api", "pipeline_step", "start-up:Program", 4711, json!({ "step": "UseRoleCheck", "position": "first" }));
    world.fact("api", "pipeline_step", "start-up:Program", 4712, json!({ "step": "UseEndpoints", "position": "second" }));
    world.fact("api", "registration", "start-up:Program", 4713, json!({ "package": "Dapper" }));
    world.root("Search: fact pipeline_step");
    let document = brief(&world.repo());
    let searches = part(&document, "searches")["searches"].as_array().cloned().unwrap_or_default();
    assert_eq!(searches.len(), 1, "{document:#}");
    assert!(searches[0]["search"].as_str().is_some_and(|search| search.contains("fact pipeline_step")), "{document:#}");
    let rows: Vec<String> = searches[0]["result"].as_array().into_iter().flatten().map(Value::to_string).collect();
    assert_eq!(rows.len(), 2, "{document:#}");
    for (step, position) in [("UseRoleCheck", "first"), ("UseEndpoints", "second")] {
        let found = rows.iter().any(|row| row.contains(step) && row.contains(position) && row.contains("step"));
        assert!(found, "no row with the columns of {step}: {document:#}");
    }
    let all = rows.join("\n").replace('\\', "");
    for unwanted in ["471", "\"line\"", "Dapper"] {
        assert!(!all.contains(unwanted), "{unwanted:?} does not belong in: {document:#}");
    }
}

// behavior-alpha-14-reviews: For a `Resource:` line the brief lists the units that define or use the resource
#[test]
fn a_resource_line_lists_the_units_that_define_or_use_it() {
    let mut world = World::approval();
    for spec in ["settings:AppSettings", "policy:LimitsReader", "policy:DaysReader", "policy:LimitsFlag"] {
        world.unit("api", spec);
    }
    world.edge("api", "settings:AppSettings", "setting", "Payouts:Limits", "defines");
    world.edge("api", "policy:LimitsReader", "setting", "Payouts:Limits", "uses");
    world.edge("api", "policy:DaysReader", "setting", "Payouts:Days", "uses");
    world.edge("api", "policy:LimitsFlag", "flag", "Payouts:Limits", "uses");
    world.root("Resource: setting Payouts:Limits, in api");
    let document = brief(&world.repo());
    assert_units(&document, "resources", &["api:AppSettings", "api:LimitsReader"]);
    let resources = units_of(&document, "resources");
    assert_eq!(resources["api:LimitsReader"], set_of(&["api/Policies/LimitsReader.txt"]), "{document:#}");
    assert_eq!(resources["api:AppSettings"], set_of(&["api/Settings/AppSettings.txt"]), "{document:#}");
    assert_units(&document, "owned", &["api:ApprovePayout"]);
}

// behavior-alpha-14-reviews: A `Resource:` line of a table that `resources` maps to `payouts-db` lists the units of `api` whose edges name that table in `payouts-db`
#[test]
fn a_mapped_table_lists_the_units_of_api() {
    let mut world = World::approval();
    world.area("api").entry = "resources = { table = \"payouts-db\" }\n";
    world.external.push("payouts-db");
    for spec in ["policy:PayoutMapping", "policy:PayoutSender", "policy:RefundMapping", "settings:AppSettings"] {
        world.unit("api", spec);
    }
    world.edge("api", "policy:PayoutMapping", "table", "payouts", "defines");
    world.edge("api", "policy:PayoutSender", "table", "payouts", "uses");
    world.edge("api", "policy:RefundMapping", "table", "refunds", "defines");
    world.edge("api", "settings:AppSettings", "setting", "payouts", "defines");
    world.root("Resource: table payouts, in payouts-db");
    let document = brief(&world.repo());
    assert_units(&document, "resources", &["api:PayoutMapping", "api:PayoutSender"]);
}

// Rules over watched units

const SLICE_GUIDE: &str = "Does the slice do one operation?";
const NAME_GUIDE: &str = "Would the caller recognize the name?";
const AREA_GUIDE: &str = "Is every amount kept in cents?";

fn rule(id: &str, more: &str) -> String {
    format!("\n[[rule]]\nid = \"{id}\"\nsays = \"What {id} asks.\"\nauthor_guide = \"Guide the author of {id}.\"\n{more}")
}

/// A rule that the core judges, over the settings that code defines.
const CHECKED: &str = "forbidden = { fact = \"resource\", where = [{ kind = \"setting\", edge = \"defines\" }] }\n";

/// `api` with one rule for each way a rule can stand to the watched slice. The private unit of the
/// kind `helper` is referenced by nothing, so no review of the approval watches it.
fn ruled() -> World {
    let mut world = World::approval();
    world.unit("api", "helper:Formats");
    world.area("api").further = [
        rule("one-operation-per-slice", &format!("{CHECKED}applies_to = {{ kind = \"slice\" }}\nreviewer_guide = \"{SLICE_GUIDE}\"\n")),
        rule("named-for-the-action", &format!("level = \"review\"\napplies_to = {{ role = \"operation\" }}\nreviewer_guide = \"{NAME_GUIDE}\"\n")),
        rule("amounts-in-cents", &format!("level = \"review\"\nreviewer_guide = \"{AREA_GUIDE}\"\n")),
        rule("no-guide-for-a-reviewer", &format!("{CHECKED}applies_to = {{ kind = \"slice\" }}\n")),
        rule("jobs-are-idempotent", "level = \"review\"\napplies_to = { kind = \"job\" }\nreviewer_guide = \"Can the job run twice?\"\n"),
        rule("helpers-are-pure", "level = \"review\"\napplies_to = { kind = \"helper\" }\nreviewer_guide = \"Does the helper keep state?\"\n"),
    ]
    .concat();
    world
}

/// The rules of the brief by id.
fn rules_of(document: &Value) -> BTreeMap<String, Value> {
    document["rules"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|rule| (rule["id"].as_str().unwrap_or_default().to_string(), rule.clone()))
        .collect()
}

#[track_caller]
fn assert_rule(document: &Value, id: &str, guide: &str) {
    let rules = rules_of(document);
    let rule = rules.get(id).unwrap_or_else(|| panic!("the rule `{id}` is not listed: {document:#}"));
    assert_eq!(rule["says"], format!("What {id} asks."), "{document:#}");
    assert_eq!(rule["reviewer_guide"], guide, "{document:#}");
}

fn ruled_brief() -> Value {
    brief(&ruled().repo())
}

// behavior-alpha-14-reviews: The brief lists each rule with a `reviewer_guide` over a watched unit, with its id, its `says` and its `reviewer_guide`
#[test]
fn each_rule_with_a_reviewer_guide_over_a_watched_unit_is_listed() {
    let repo = ruled().repo();
    let document = brief(&repo);
    assert_rule(&document, "one-operation-per-slice", SLICE_GUIDE);
    assert_rule(&document, "named-for-the-action", NAME_GUIDE);
    assert_rule(&document, "amounts-in-cents", AREA_GUIDE);
    let listed: BTreeSet<String> = rules_of(&document).into_keys().collect();
    assert_eq!(listed, set_of(&["one-operation-per-slice", "named-for-the-action", "amounts-in-cents"]), "{document:#}");
    let text = repo.azimuth(&["review", "brief", APPROVAL]);
    text.expect_status(0);
    for wanted in ["rules over watched units", "one-operation-per-slice", "named-for-the-action", "amounts-in-cents"] {
        assert!(text.stdout.contains(wanted), "{wanted:?} is missing from:\n{}", text.stdout);
    }
}

// behavior-alpha-14-reviews: A rule with `level = "review"` over a watched unit is listed
#[test]
fn a_rule_for_review_only_is_listed() {
    assert_rule(&ruled_brief(), "named-for-the-action", NAME_GUIDE);
}

// behavior-alpha-14-reviews: A rule without a `reviewer_guide` is not listed
#[test]
fn a_rule_without_a_reviewer_guide_is_not_listed() {
    let document = ruled_brief();
    let rules = rules_of(&document);
    assert!(rules.contains_key("one-operation-per-slice"), "{document:#}");
    assert!(!rules.contains_key("no-guide-for-a-reviewer"), "{document:#}");
}

// behavior-alpha-14-reviews: A rule whose `applies_to` holds no watched unit is not listed
#[test]
fn a_rule_that_applies_to_no_watched_unit_is_not_listed() {
    let document = ruled_brief();
    let rules = rules_of(&document);
    assert!(rules.contains_key("one-operation-per-slice"), "{document:#}");
    for absent in ["jobs-are-idempotent", "helpers-are-pure"] {
        assert!(!rules.contains_key(absent), "{document:#}");
    }
}

// behavior-alpha-14-reviews: The brief does not print the `author_guide` of a rule
#[test]
fn the_author_guide_is_not_printed() {
    let repo = ruled().repo();
    let document = brief(&repo);
    assert_rule(&document, "one-operation-per-slice", SLICE_GUIDE);
    assert!(!document.to_string().contains("Guide the author"), "{document:#}");
    let text = repo.azimuth(&["review", "brief", APPROVAL]);
    text.expect_status(0);
    assert!(text.stdout.contains("one-operation-per-slice"), "{}", text.stdout);
    assert!(!text.stdout.contains("Guide the author"), "{}", text.stdout);
}

// The graph builders

fn value_after(start: &Value, flag: &str) -> String {
    let args = strings_of(&start["args"]);
    let at = args.iter().position(|arg| arg == flag).unwrap_or_else(|| panic!("no `{flag}`: {start:#}"));
    args[at + 1].clone()
}

// behavior-alpha-14-reviews: The brief reads the graph documents through the builders' caches, as the reading commands do
#[test]
fn the_brief_starts_the_builder_with_the_cache_of_the_reading_commands() {
    let repo = World::approval().repo();
    repo.azimuth(&["status"]).expect_status(0);
    let of_status = repo.graph_builder_starts();
    let cache = value_after(of_status.first().expect("status starts the builder"), "--cache");
    repo.clear_log();
    let output = repo.azimuth(&["review", "brief", APPROVAL]);
    output.expect_status(0);
    let starts = repo.graph_builder_starts();
    assert_eq!(starts.len(), 1, "the brief starts the builder of api once: {starts:#?}\n{}", output.text());
    assert_eq!(value_after(&starts[0], "--area"), "api");
    assert_eq!(value_after(&starts[0], "--cache"), cache);
}

// behavior-alpha-14-reviews: While the graph builder of an area that the review watches fails, `azimuth review brief` names the structure profile and the fault and ends with status 2
#[test]
fn a_failing_builder_of_a_watched_area_stops_the_brief() {
    let mut world = World::approval();
    world.area("api").fails = true;
    let repo = world.repo();
    let structure = repo.azimuth(&["structure", "units"]);
    structure.expect_status(2);
    let fault = structure.stderr.lines().find(|line| line.contains(API_PROFILE)).unwrap_or_else(|| panic!("{}", structure.text()));
    for args in [vec!["review", "brief", APPROVAL], vec!["review", "brief", APPROVAL, "--json"]] {
        let output = repo.azimuth(&args);
        output.expect_status(2);
        assert!(output.text().contains(fault), "{fault:?} is missing from:\n{}", output.text());
        assert!(!output.stdout.contains("review of") && !output.stdout.contains("review-brief-1"), "{}", output.text());
    }
}

// behavior-alpha-14-reviews: A failing builder of an area that the review does not watch does not stop the brief
#[test]
fn a_failing_builder_of_an_unwatched_area_does_not_stop_the_brief() {
    let mut world = World::approval();
    world.add_area("website", true);
    world.unit("website", "page:PayoutPage");
    world.area("website").fails = true;
    let repo = world.repo();
    repo.azimuth(&["structure", "units"]).expect_status(2);
    assert_units(&brief(&repo), "owned", &["api:ApprovePayout"]);
}

// behavior-alpha-14-reviews: While the builder of an area of a component that a suite of the review's Checks starts fails, `azimuth review brief` ends with status 2, although no line and no test of the review names that area
#[test]
fn a_failing_builder_of_a_started_component_stops_the_brief() {
    let mut world = World::approval();
    world.add_area("partners", true);
    world.unit("partners", "setup:PartnersSetup");
    world.area("partners").fails = true;
    let repo = world.repo();
    let project = std::fs::read_to_string(repo.path(PROJECT_FILE)).expect("the project file");
    assert!(project.contains("starts = [\"api\"]"), "{project}");
    repo.write(PROJECT_FILE, &project.replace("starts = [\"api\"]", "starts = [\"api\", \"partners\"]"));
    repo.commit_all("the API tests start partners");
    let output = repo.azimuth(&["review", "brief", APPROVAL]);
    output.expect_status(2);
    assert!(output.text().contains("azimuth/structure/partners.toml"), "{}", output.text());
}

// Areas of a repository that is not read here

/// The payouts workspace with the review of `payouts-are-listed` required, whose entry holds
/// `lines`. The model repository has no `.azimuth/checkouts.toml`, so `payouts-cli` is not read.
fn listing_beside_the_cli(lines: &str) -> Workspace {
    let workspace = Workspace::new();
    workspace.model.write(
        "azimuth/capabilities/payouts/realization.md",
        &format!("### Requirement: payouts-are-listed\nUnit: file api/payouts.txt, in api\n{lines}"),
    );
    workspace.model.replace(
        "azimuth/capabilities/payouts/verification.md",
        "### Requirement: payouts-are-listed\n",
        "### Requirement: payouts-are-listed\nReview: required\n",
    );
    workspace.model.commit_all("the listing is reviewed");
    workspace
}

/// The brief stops and names `payouts-cli`, and no longer stops once its checkout is named.
#[track_caller]
fn assert_stops_until_the_cli_is_read(workspace: &Workspace) {
    let args = ["review", "brief", "payouts-are-listed"];
    let output = workspace.model.azimuth(&args);
    output.expect_status(2);
    assert!(output.text().contains(&format!("`{CODE_REPOSITORY}`")), "{}", output.text());
    workspace.model.write(CHECKOUTS_FILE, &format!("{CODE_REPOSITORY} = \"../{CODE_REPOSITORY}\"\n"));
    workspace.model.azimuth(&args).expect_status(0);
}

// behavior-alpha-14-reviews: When the repository of an area that a `Unit:` or `Kind:` line of the review names is not read here, `azimuth review brief` ends with status 2 and names that repository
#[test]
fn a_named_area_of_an_unread_repository_stops_the_brief() {
    let workspace = listing_beside_the_cli("Unit: file cli/main.txt, in cli\n");
    assert_stops_until_the_cli_is_read(&workspace);
}

// behavior-alpha-14-reviews: When the repository of an area of a component that a suite of the review's Checks starts is not read here, `azimuth review brief` ends with status 2 and names that repository
#[test]
fn a_started_area_of_an_unread_repository_stops_the_brief() {
    let workspace = listing_beside_the_cli("");
    workspace.model.replace(
        PROJECT_FILE,
        "name = \"api-checks\"\narea = \"api\"\n",
        "name = \"api-checks\"\narea = \"api\"\nstarts = [\"cli\"]\n",
    );
    workspace.model.append(PROJECT_FILE, "\n[[component]]\nname = \"cli\"\nareas = [\"cli\"]\n");
    workspace.model.commit_all("the API checks start the cli");
    assert_stops_until_the_cli_is_read(&workspace);
}
