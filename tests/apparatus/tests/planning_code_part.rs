//! Step 27 of docs/increments/alpha-14-planning.md: the code part of each Check, as far as code units
//! and their closure go. The builder is `test-graph-builder`, which prints the document a test
//! wrote.
//!
//! Each test runs the Checks once, so that all are kept, edits files, and reads from
//! `azimuth status` which Checks are owed. Every suite has a guard Check, `a-<component>-answers`,
//! whose one test uses nothing and whose id sorts first. It is the floor Check of its suite, so a
//! test of a narrowed result leaves the guards out of what it compares.

use std::collections::{BTreeMap, BTreeSet};

use azimuth_tests::*;
use serde_json::Value;

const APPROVES: &str = "approves-a-pending-payout";
const REFUNDS: &str = "refunds-a-paid-payout";
const REJECTS: &str = "rejects-a-pending-payout";
const CREATES: &str = "creates-a-payout";
const SCHEDULES: &str = "schedules-a-payout";
const OPENS: &str = "opens-the-page-of-a-payout";

const API_GUARD: &str = "a-api-answers";
const WORKER_GUARD: &str = "a-worker-answers";
const WEBSITE_GUARD: &str = "a-website-answers";

const APPROVE_ROUTE: &str = "POST /api/payouts/{id}/approve";
const REFUND_ROUTE: &str = "POST /api/payouts/{id}/refund";
const REJECT_ROUTE: &str = "POST /api/payouts/{id}/reject";
const CREATE_ROUTE: &str = "POST /api/payouts";

/// Each kind with its folder, its role and its further lines.
const KINDS: [(&str, &str, &str, &str); 12] = [
    ("slice", "slices", "operation", "discovered_through = \"Payouts.IEndpoint\"\n"),
    ("handler", "handlers", "operation", "reached_with = \"T\"\n"),
    ("shared", "shared", "shared", ""),
    ("event", "events", "shared", ""),
    ("entity", "entities", "shared", ""),
    ("context", "contexts", "shared", "follow = \"used properties\"\n"),
    ("policy", "policy", "private", ""),
    ("router", "routers", "private", ""),
    ("start-up", "root", "global", ""),
    ("setup", "setup", "setup", ""),
    ("harness", "harness", "apparatus", ""),
    ("test", "tests", "test", ""),
];

/// Only an area that holds a migration declares the kind, so no other test reads `schema`.
const MIGRATION: (&str, &str, &str, &str) = ("migration", "migrations", "global", "schema = true\n");

fn kind_named(kind: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    KINDS
        .into_iter()
        .chain([MIGRATION])
        .find(|(known, ..)| *known == kind)
        .unwrap_or_else(|| panic!("no kind `{kind}`"))
}

fn text_of_nine_lines(name: &str) -> String {
    (1..=9).map(|line| format!("{name}, line {line}\n")).collect()
}

// The graph of one area

#[derive(Default)]
struct Code {
    area: String,
    units: Vec<Value>,
    references: Vec<Value>,
    implementations: Vec<Value>,
    needs: Vec<Value>,
    offers: Vec<Value>,
    tests: Vec<Value>,
    unreadable: Vec<Value>,
    /// The file of each unit, by its name.
    files: BTreeMap<String, String>,
    written: BTreeMap<String, String>,
    profiled: bool,
    builder_fails: bool,
    rules: String,
}

impl Code {
    fn file(&self, unit: &str) -> String {
        self.files.get(unit).cloned().unwrap_or_else(|| panic!("no unit `{unit}` in `{}`", self.area))
    }

    /// A unit in its own file, `<area>/<folder of the kind>/<name>.txt`.
    fn unit(&mut self, kind: &str, name: &str) -> String {
        let (_, folder, ..) = kind_named(kind);
        let file = format!("{}/{folder}/{name}.txt", self.area);
        self.unit_in_files(kind, name, &[(&file, 1, 9)]);
        file
    }

    fn unit_in_files(&mut self, kind: &str, name: &str, files: &[(&str, u64, u64)]) {
        let (_, _, role, _) = kind_named(kind);
        let entries: Vec<Value> = files
            .iter()
            .map(|(file, first_line, last_line)| json!({ "file": file, "first_line": first_line, "last_line": last_line }))
            .collect();
        for (file, ..) in files {
            self.written.insert(file.to_string(), text_of_nine_lines(name));
        }
        self.files.insert(name.to_string(), files[0].0.to_string());
        self.units.push(json!({ "name": name, "kind": kind, "role": role, "files": entries }));
    }

    fn refer(&mut self, from: &str, to: &str) {
        let file = self.file(from);
        self.references.push(json!({ "from": from, "to": to, "member": "Run", "file": file, "line": 6 }));
    }

    fn call(&mut self, from: &str, to: &str, member: &str) {
        let file = self.file(from);
        self.references.push(json!({ "from": from, "to": to, "member": member, "file": file, "line": 6 }));
    }

    fn name_only(&mut self, from: &str, to: &str) {
        let file = self.file(from);
        self.references.push(json!({ "from": from, "to": to, "file": file, "line": 6 }));
    }

    fn register(&mut self, from: &str, to: &str) {
        let file = self.file(from);
        self.references.push(json!({ "from": from, "to": to, "member": "Run", "registers": true, "file": file, "line": 6 }));
    }

    fn refer_into(&mut self, from: &str, to_file: &str) {
        let file = self.file(from);
        self.references.push(json!({ "from": from, "to_file": to_file, "to_line": 6, "member": "Run", "file": file, "line": 7 }));
    }

    fn property(&mut self, from: &str, to: &str, property: &str) {
        let file = self.file(from);
        self.references.push(json!({ "from": from, "to": to, "in_property": property, "file": file, "line": 5 }));
    }

    fn implement(&mut self, unit: &str, interface: &str, members: &[&str]) {
        let file = self.file(unit);
        self.implementations.push(json!({ "unit": unit, "interface": interface, "interface_type": format!("Payouts.{interface}"),
            "members": members, "file": file, "line": 4 }));
    }

    fn implement_into(&mut self, unit: &str, interface_file: &str, members: &[&str]) {
        let file = self.file(unit);
        self.implementations.push(json!({ "unit": unit, "interface_file": interface_file, "interface_line": 6,
            "interface_type": "Payouts.IPayoutRule", "members": members, "file": file, "line": 4 }));
    }

    fn reached_with(&mut self, unit: &str, types: &[Value]) {
        let entry = self.units.iter_mut().find(|entry| entry["name"] == unit).unwrap_or_else(|| panic!("no unit `{unit}`"));
        entry["reached_with"] = types.to_vec().into();
    }

    fn need(&mut self, unit: &str, address: &str) {
        let file = self.file(unit);
        self.needs.push(json!({ "unit": unit, "kind": "route", "address": address, "file": file, "line": 6 }));
    }

    fn offer(&mut self, unit: &str, address: &str) {
        let file = self.file(unit);
        self.offers.push(json!({ "unit": unit, "kind": "route", "address": address, "file": file, "line": 4 }));
    }

    /// A slice that offers a route.
    fn slice(&mut self, name: &str, route: &str) -> String {
        let file = self.unit("slice", name);
        self.offer(name, route);
        file
    }

    fn document(&self) -> Value {
        graph_document(json!({
            "units": self.units,
            "references": self.references,
            "implementations": self.implementations,
            "needs": self.needs,
            "offers": self.offers,
            "tests": self.tests,
            "unreadable": self.unreadable,
        }))
    }
}

// The repository

/// What one test uses: needs as addresses with the component, units of its area, and files of
/// other areas.
#[derive(Default, Clone, Copy)]
struct Uses<'a> {
    needs: &'a [&'a str],
    units: &'a [&'a str],
    files: &'a [&'a str],
}

struct Suite {
    name: String,
    area: String,
    path: String,
    starts: Vec<String>,
}

#[derive(Default)]
struct World {
    areas: Vec<Code>,
    components: Vec<(String, Vec<String>)>,
    suites: Vec<Suite>,
    /// Each Check with its suite.
    checks: Vec<(String, String)>,
    files: BTreeMap<String, String>,
}

impl World {
    fn area(&mut self, name: &str) -> &mut Code {
        if !self.areas.iter().any(|code| code.area == name) {
            self.areas.push(Code { area: name.to_string(), profiled: true, ..Code::default() });
        }
        self.areas.iter_mut().find(|code| code.area == name).expect("the area")
    }

    fn component(&mut self, name: &str, areas: &[&str]) {
        for area in areas {
            self.area(area);
        }
        self.components.push((name.to_string(), areas.iter().map(|area| area.to_string()).collect()));
    }

    /// A suite of an area, in the folder `<area>/<folder>`.
    fn suite(&mut self, name: &str, area: &str, folder: &str, starts: &[&str]) {
        self.suites.push(Suite {
            name: name.to_string(),
            area: area.to_string(),
            path: format!("{area}/{folder}"),
            starts: starts.iter().map(|start| start.to_string()).collect(),
        });
    }

    fn suite_named(&self, name: &str) -> (String, String) {
        let suite = self.suites.iter().find(|suite| suite.name == name).unwrap_or_else(|| panic!("no suite `{name}`"));
        (suite.area.clone(), suite.path.clone())
    }

    /// A test file of a suite, which is one test unit. `entries` holds for each test its first and
    /// last line and what it uses.
    fn test_file(&mut self, suite: &str, unit: &str, text: &str, entries: &[(u64, u64, Uses)]) -> String {
        let (area, path) = self.suite_named(suite);
        let file = format!("{path}/{}.test", unit.replace("::", "_"));
        let lines = text.lines().count() as u64;
        let code = self.area(&area);
        code.unit_in_files("test", unit, &[(&file, 1, lines)]);
        code.written.remove(&file);
        for (first_line, last_line, uses) in entries {
            let mut references = Vec::new();
            for to in uses.units {
                references.push(json!({ "to": to, "member": "Run" }));
                code.refer(unit, to);
            }
            for to_file in uses.files {
                references.push(json!({ "to_file": to_file, "to_line": 6, "member": "Run" }));
                code.refer_into(unit, to_file);
            }
            for address in uses.needs {
                code.need(unit, address);
            }
            code.tests.push(json!({ "unit": unit, "file": file, "first_line": first_line, "last_line": last_line,
                "references": references, "needs": uses.needs, "unread": [] }));
        }
        self.files.insert(file.clone(), text.to_string());
        file
    }

    /// A Check with one test in a file of its own.
    fn check(&mut self, suite: &str, check: &str, unit: &str, uses: Uses) -> String {
        self.checks.push((check.to_string(), suite.to_string()));
        let text = format!("# Check: {check}\ntest: {check}\noutcome: passed\n");
        self.test_file(suite, unit, &text, &[(1, 3, uses)])
    }

    /// The component `api` with the slices `ApprovePayout`, which references `ApprovalPolicy`, and
    /// `RefundPayout`, and a suite with a Check of each and the guard.
    fn payouts() -> World {
        let mut world = World::default();
        world.component("api", &["api"]);
        let api = world.area("api");
        api.slice("ApprovePayout", APPROVE_ROUTE);
        api.slice("RefundPayout", REFUND_ROUTE);
        api.unit("policy", "ApprovalPolicy");
        api.refer("ApprovePayout", "ApprovalPolicy");
        world.suite("api-tests", "api", "tests", &["api"]);
        world.check("api-tests", API_GUARD, "ApiAnswers", Uses::default());
        world.check("api-tests", APPROVES, "ApproveTests", Uses { needs: &["api: POST /api/payouts/{id}/approve"], ..Uses::default() });
        world.check("api-tests", REFUNDS, "RefundTests", Uses { needs: &["api: POST /api/payouts/{id}/refund"], ..Uses::default() });
        world
    }

    /// Adds the component `worker` and its suite with the guard.
    fn with_worker(&mut self) {
        self.component("worker", &["worker"]);
        self.suite("worker-tests", "worker", "tests", &["worker"]);
        self.check("worker-tests", WORKER_GUARD, "WorkerAnswers", Uses::default());
    }

    /// Adds the component `website` and its suite with the guard.
    fn with_website(&mut self) {
        self.component("website", &["website"]);
        self.suite("website-tests", "website", "tests", &["website"]);
        self.check("website-tests", WEBSITE_GUARD, "WebsiteAnswers", Uses::default());
    }

    fn write(&self) -> Repo {
        let repo = Repo::in_new_folder("payouts", "main");
        let mut project = format!("cli = \"{}\"\n\n[[repository]]\nname = \"payouts\"\ntarget = \"main\"\n", cli_version());
        let mut repository = "model_repository = \"payouts\"\nname = \"payouts\"\n".to_string();
        for (name, areas) in &self.components {
            let held: Vec<String> = areas.iter().map(|area| format!("\"{area}\"")).collect();
            project.push_str(&format!("\n[[component]]\nname = \"{name}\"\nareas = [{}]\n", held.join(", ")));
        }
        project.push_str("\n[[area]]\nname = \"model\"\nrepository = \"payouts\"\n");
        repository.push_str("\n[[area]]\nname = \"model\"\nmounts = [\"azimuth\"]\n");
        for code in &self.areas {
            let area = &code.area;
            project.push_str(&format!("\n[[area]]\nname = \"{area}\"\nrepository = \"payouts\"\n"));
            repository.push_str(&format!("\n[[area]]\nname = \"{area}\"\nmounts = [\"{area}\"]\n"));
            for (file, text) in &code.written {
                repo.write(file, text);
            }
            if !code.profiled {
                continue;
            }
            repository.push_str(&format!("profile = \"azimuth/structure/{area}.toml\"\n"));
            let graph = repo.beside(&format!("{area}.json"));
            let failure = if code.builder_fails { " --fail broken" } else { "" };
            let holds_migration = code.units.iter().any(|unit| unit["kind"] == MIGRATION.0);
            let kinds: String = KINDS
                .into_iter()
                .chain(holds_migration.then_some(MIGRATION))
                .map(|(kind, folder, role, lines)| {
                    let extension = if kind == "test" { "test" } else { "txt" };
                    format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"**/{folder}/{{Name}}.{extension}\" }}\nunit_name = \"{{Name}}\"\n{lines}")
                })
                .collect();
            let builder = graph_builder_table(&format!("--document {}{failure}", graph.display()));
            repo.write(&format!("azimuth/structure/{area}.toml"), &format!("managed = [\"{area}\"]\n\n{builder}{kinds}{}", code.rules));
            repo.write_graph(&format!("{area}.json"), &code.document());
        }
        for suite in &self.suites {
            let starts: Vec<String> = suite.starts.iter().map(|start| format!("\"{start}\"")).collect();
            project.push_str(&format!(
                "\n[[suite]]\nname = \"{}\"\narea = \"{}\"\npath = \"{}\"\nadapter = \"text-suite-adapter\"\nmarker = \"# Check: <id>\"\nneeds = []\nstarts = [{}]\n",
                suite.name, suite.area, suite.path, starts.join(", ")
            ));
        }
        for (file, text) in &self.files {
            repo.write(file, text);
        }
        let mut intent = "# Payouts\n\nA payout sends money to a person.\n\n### Requirement: payouts-are-safe\nA payout is sent once.\nReason: a second payout loses money.\n".to_string();
        let mut verification = "### Requirement: payouts-are-safe\n".to_string();
        for (check, suite) in &self.checks {
            intent.push_str(&format!("\n#### Scenario: {check}\nThe payout is handled.\n"));
            verification.push_str(&format!("#### Scenario: {check}\n- Check: {check}\n  Suite: {suite}\n  The payout is handled.\n\n"));
        }
        repo.write("azimuth/capabilities/payouts/intent.md", &intent);
        repo.write("azimuth/capabilities/payouts/verification.md", &verification);
        repo.write(PROJECT_FILE, &project);
        repo.write(REPOSITORY_FILE, &repository);
        repo.commit_all("the payouts project");
        repo
    }

    /// The repository after a run that keeps every Check.
    fn kept(&self) -> Repo {
        let repo = self.write();
        let run = repo.azimuth(&["run", "--json"]);
        assert!(owed(&repo).is_empty(), "not every Check is kept after the run:\n{}", run.text());
        repo
    }
}

// What status says

fn owed(repo: &Repo) -> BTreeSet<String> {
    let status = repo.status_json();
    let checks = status_checks(&status);
    assert!(!checks.is_empty(), "status lists no Check: {status:#}");
    checks
        .into_iter()
        .filter(|(_, check)| check["state"] != "kept")
        .map(|(id, _)| id)
        .collect()
}

fn owed_after(repo: &Repo, file: &str) -> BTreeSet<String> {
    repo.append(file, "one more line\n");
    owed(repo)
}

/// The owed Checks without the guards, which the floor of a suite may owe.
fn narrowed_after(repo: &Repo, file: &str) -> BTreeSet<String> {
    owed_after(repo, file).into_iter().filter(|check| !check.starts_with("a-")).collect()
}

fn checks(ids: &[&str]) -> BTreeSet<String> {
    set_of(ids)
}

// What the tests of a Check reach

// behavior-alpha-14-planning: With a structure profile that manages the whole area, an edit of the slice `Payouts/RefundPayout`, which no test of a Check of `ApprovePayout` reaches, leaves that Check kept
#[test]
fn an_unreached_slice_leaves_the_check_kept() {
    let repo = World::payouts().kept();
    assert_eq!(narrowed_after(&repo, "api/slices/RefundPayout.txt"), checks(&[REFUNDS]));
}

// behavior-alpha-14-planning: An edit of the slice that offers the route a test of the Check needs owes the Check
#[test]
fn the_slice_that_offers_a_needed_route_owes_the_check() {
    let repo = World::payouts().kept();
    assert_eq!(narrowed_after(&repo, "api/slices/ApprovePayout.txt"), checks(&[APPROVES]));
}

// behavior-alpha-14-planning: An edit of a unit that a test references directly owes the Check
#[test]
fn a_directly_referenced_unit_owes_the_check() {
    let mut world = World::payouts();
    let money = world.area("api").unit("shared", "Money");
    world.check("api-tests", CREATES, "MoneyTests", Uses { units: &["Money"], ..Uses::default() });
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &money), checks(&[CREATES]));
}

// behavior-alpha-14-planning: A unit that a reached unit references joins the Check's inputs, such as the approval policy that the slice references
#[test]
fn a_unit_that_a_reached_unit_references_joins() {
    let repo = World::payouts().kept();
    assert_eq!(narrowed_after(&repo, "api/policy/ApprovalPolicy.txt"), checks(&[APPROVES]));
}

// behavior-alpha-14-planning: An edit of a global unit of a component that the suite starts owes every Check of the suite
#[test]
fn a_global_unit_owes_every_check_of_the_suite() {
    let mut world = World::payouts();
    let middleware = world.area("api").unit("start-up", "AuthMiddleware");
    let repo = world.kept();
    assert_eq!(owed_after(&repo, &middleware), checks(&[API_GUARD, APPROVES, REFUNDS]));
}

// behavior-alpha-14-planning: An edit of a shared unit that a global unit references owes every Check of the suites that start the component
#[test]
fn a_helper_of_global_code_owes_every_suite_that_starts_the_component() {
    let mut world = World::payouts();
    let api = world.area("api");
    api.unit("start-up", "AuthMiddleware");
    let sessions = api.unit("shared", "SessionList");
    api.refer("AuthMiddleware", "SessionList");
    world.suite("journey-tests", "api", "journeys", &["api"]);
    world.check("journey-tests", CREATES, "Journey", Uses::default());
    let repo = world.kept();
    assert_eq!(owed_after(&repo, &sessions), checks(&[API_GUARD, APPROVES, REFUNDS, CREATES]));
}

// behavior-alpha-14-planning: An edit of a test file of the Check owes it
#[test]
fn a_test_file_of_the_check_owes_it() {
    let repo = World::payouts().kept();
    assert_eq!(narrowed_after(&repo, "api/tests/ApproveTests.test"), checks(&[APPROVES]));
}

// behavior-alpha-14-planning: An edit of apparatus that a test of the Check reaches owes the Check
#[test]
fn reached_apparatus_owes_the_check() {
    let mut world = World::payouts();
    let builder = world.area("api").unit("harness", "PayoutBuilder");
    world.check("api-tests", CREATES, "BuilderTests", Uses { units: &["PayoutBuilder"], ..Uses::default() });
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &builder), checks(&[CREATES]));
}

/// Two tests of one test file, each with a marker of its own Check on its method.
fn approve_and_reject_in_one_file(world: &mut World, approve: Uses, reject: Uses) {
    for check in [APPROVES, REJECTS] {
        world.checks.push((check.to_string(), "api-tests".to_string()));
    }
    let text = format!("test: {APPROVES}\n# Check: {APPROVES}\noutcome: passed\ntest: {REJECTS}\n# Check: {REJECTS}\noutcome: passed\n");
    world.test_file("api-tests", "DecisionTests", &text, &[(1, 3, approve), (4, 6, reject)]);
}

/// The payouts world whose `ApprovePayout` Check stands on a test method beside a test of another
/// Check.
fn payouts_without_an_approve_check() -> World {
    let mut world = World::payouts();
    world.checks.retain(|(check, _)| check != APPROVES);
    world.files.remove("api/tests/ApproveTests.test");
    let api = world.area("api");
    api.units.retain(|unit| unit["name"] != "ApproveTests");
    api.tests.retain(|test| test["unit"] != "ApproveTests");
    api.needs.retain(|need| need["unit"] != "ApproveTests");
    world
}

// behavior-alpha-14-planning: Apparatus that a test class references outside its test methods, such as a class fixture, joins the Checks of the class's tests
#[test]
fn a_class_fixture_joins_the_checks_of_every_test_of_its_class() {
    let mut world = payouts_without_an_approve_check();
    world.area("api").slice("RejectPayout", REJECT_ROUTE);
    approve_and_reject_in_one_file(
        &mut world,
        Uses { needs: &["api: POST /api/payouts/{id}/approve"], ..Uses::default() },
        Uses { needs: &["api: POST /api/payouts/{id}/reject"], ..Uses::default() },
    );
    let api = world.area("api");
    let stand_in = api.unit("harness", "BankStandIn");
    api.refer("DecisionTests", "BankStandIn");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &stand_in), checks(&[APPROVES, REJECTS]));
}

// behavior-alpha-14-planning: An edit of an operation that apparatus references owes the Checks whose tests reach that apparatus
#[test]
fn an_operation_that_apparatus_references_owes_the_checks_that_reach_the_apparatus() {
    let mut world = World::payouts();
    let api = world.area("api");
    let create = api.slice("CreatePayout", CREATE_ROUTE);
    api.unit("harness", "PayoutBuilder");
    api.refer("PayoutBuilder", "CreatePayout");
    world.check("api-tests", CREATES, "BuilderTests", Uses { units: &["PayoutBuilder"], ..Uses::default() });
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &create), checks(&[CREATES]));
}

// behavior-alpha-14-planning: An edit of a test file that holds no test of the Check, and that no test of the Check reaches, leaves the Check kept
#[test]
fn a_test_file_of_another_check_leaves_the_check_kept() {
    let repo = World::payouts().kept();
    assert_eq!(narrowed_after(&repo, "api/tests/RefundTests.test"), checks(&[REFUNDS]));
}

// behavior-alpha-14-planning: An edit of a unit that a test of another Check reaches, and no test of this one, leaves this Check kept
#[test]
fn a_unit_that_only_another_check_reaches_leaves_the_check_kept() {
    let mut world = World::payouts();
    let money = world.area("api").unit("shared", "Money");
    world.check("api-tests", CREATES, "MoneyTests", Uses { units: &["Money"], ..Uses::default() });
    let repo = world.kept();
    let owed = narrowed_after(&repo, &money);
    assert!(!owed.contains(APPROVES), "{owed:?}");
}

// References into other areas

// behavior-alpha-14-planning: A reference into another area puts the unit whose lines hold `to_line` into the code part, also where that area belongs to another component
#[test]
fn a_reference_into_another_area_reaches_the_unit_at_the_line() {
    let mut world = World::payouts();
    world.with_worker();
    let calendar = world.area("worker").unit("shared", "Calendar");
    world.area("api").refer_into("ApprovePayout", &calendar);
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &calendar), checks(&[APPROVES]));
}

/// The library area `domain` with `PayoutSchedule`, which the slice `RunSchedule` of `worker`
/// calls, and a Check of `worker-tests` that reaches that slice.
fn worker_with_a_schedule() -> (World, String) {
    let mut world = World::payouts();
    world.with_worker();
    let schedule = world.area("domain").unit("shared", "PayoutSchedule");
    let worker = world.area("worker");
    worker.unit("slice", "RunSchedule");
    worker.refer_into("RunSchedule", &schedule);
    world.check("worker-tests", SCHEDULES, "ScheduleTests", Uses { units: &["RunSchedule"], ..Uses::default() });
    (world, schedule)
}

// behavior-alpha-14-planning: A Check of `worker-tests` whose code part holds the caller of `PayoutSchedule.Next` is owed after an edit of `PayoutSchedule`
#[test]
fn a_library_unit_owes_the_check_that_holds_its_caller() {
    let (world, schedule) = worker_with_a_schedule();
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &schedule), checks(&[SCHEDULES]));
}

// behavior-alpha-14-planning: A test's reference into another area, with `to_file` and `to_line`, reaches the unit there
#[test]
fn a_test_reference_into_another_area_reaches() {
    let mut world = World::payouts();
    let schedule = world.area("domain").unit("shared", "PayoutSchedule");
    world.check("api-tests", SCHEDULES, "ScheduleTests", Uses { files: &[&schedule], ..Uses::default() });
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &schedule), checks(&[SCHEDULES]));
}

/// The component `worker` with a further area of this name, whose file `helper.txt` the slice
/// `ApprovePayout` of `api` references.
fn helper_of_a_further_worker_area(area: &str) -> (World, String) {
    let mut world = World::payouts();
    world.component("worker", &["worker", area]);
    world.suite("worker-tests", "worker", "tests", &["worker"]);
    world.check("worker-tests", WORKER_GUARD, "WorkerAnswers", Uses::default());
    let helper = format!("{area}/helper.txt");
    world.area(area).written.insert(helper.clone(), text_of_nine_lines("helper"));
    world.area("api").refer_into("ApprovePayout", &helper);
    (world, helper)
}

// behavior-alpha-14-planning: An edit of a file that a reached unit references and that lies in an area with no structure profile owes the Checks whose code part holds the unit
#[test]
fn a_referenced_file_of_an_area_with_no_profile_owes_through_the_unit() {
    let (mut world, helper) = helper_of_a_further_worker_area("payouts-scripts");
    world.area("payouts-scripts").profiled = false;
    let repo = world.kept();
    assert_eq!(owed_after(&repo, &helper), checks(&[WORKER_GUARD, APPROVES]));
}

// behavior-alpha-14-planning: An edit of a file that a reached unit references and whose area's builder failed owes the Checks whose code part holds the unit
#[test]
fn a_referenced_file_of_a_failed_builder_owes_through_the_unit() {
    let (mut world, helper) = helper_of_a_further_worker_area("notify");
    world.area("notify").builder_fails = true;
    let repo = world.kept();
    assert_eq!(owed_after(&repo, &helper), checks(&[WORKER_GUARD, APPROVES]));
}

// behavior-alpha-14-planning: An edit of a file that a reached unit references and that its builder lists under `unreadable` owes the Checks whose code part holds the unit
#[test]
fn a_referenced_unreadable_file_owes_through_the_unit() {
    let (mut world, helper) = helper_of_a_further_worker_area("notify");
    world.area("notify").unreadable.push(json!({ "file": helper, "reason": "line 1: unexpected end" }));
    let repo = world.kept();
    assert_eq!(owed_after(&repo, &helper), checks(&[WORKER_GUARD, APPROVES]));
}

// Interfaces

/// `ApprovePayout` calls the evaluator, which calls `Check` of `IPayoutRule`.
fn payout_rules() -> World {
    let mut world = World::payouts();
    let api = world.area("api");
    api.unit("shared", "IPayoutRule");
    api.unit("policy", "PayoutRuleEvaluator");
    api.call("PayoutRuleEvaluator", "IPayoutRule", "Check");
    api.refer("ApprovePayout", "PayoutRuleEvaluator");
    world
}

// behavior-alpha-14-planning: A call of an interface member puts every implementation that lists the member into the code part
#[test]
fn every_implementation_of_a_called_member_joins() {
    let mut world = payout_rules();
    let api = world.area("api");
    let largest = api.unit("policy", "MaxAmountRule");
    api.implement("MaxAmountRule", "IPayoutRule", &["Check"]);
    api.unit("policy", "DailyLimitRule");
    api.implement("DailyLimitRule", "IPayoutRule", &["Check"]);
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &largest), checks(&[APPROVES]));
}

// behavior-alpha-14-planning: An implementation that does not list the called member stays out of the code part
#[test]
fn an_implementation_without_the_called_member_stays_out() {
    let mut world = payout_rules();
    let api = world.area("api");
    let audit = api.unit("policy", "AuditRule");
    api.implement("AuditRule", "IPayoutRule", &["Describe"]);
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &audit), checks(&[]));
}

// behavior-alpha-14-planning: A reference that names only an interface puts no implementation into the code part
#[test]
fn a_reference_that_names_only_an_interface_reaches_no_implementation() {
    let mut world = World::payouts();
    let api = world.area("api");
    api.unit("shared", "IPayoutRule");
    api.unit("policy", "MaxAmountRule");
    api.name_only("MaxAmountRule", "IPayoutRule");
    api.implement("MaxAmountRule", "IPayoutRule", &["Check"]);
    let other = api.unit("policy", "DailyLimitRule");
    api.implement("DailyLimitRule", "IPayoutRule", &["Check"]);
    api.refer("ApprovePayout", "MaxAmountRule");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &other), checks(&[]));
}

/// `IPayoutRule` and its evaluator in the library `domain`, and `NightlyCutoffRule` in `worker`,
/// which implements the interface.
fn rules_of_a_library() -> (World, String, String) {
    let mut world = World::payouts();
    world.with_worker();
    let domain = world.area("domain");
    let interface = domain.unit("shared", "IPayoutRule");
    let evaluator = domain.unit("policy", "PayoutRuleEvaluator");
    domain.call("PayoutRuleEvaluator", "IPayoutRule", "Check");
    let worker = world.area("worker");
    let cutoff = worker.unit("policy", "NightlyCutoffRule");
    worker.implement_into("NightlyCutoffRule", &interface, &["Check"]);
    (world, evaluator, cutoff)
}

// behavior-alpha-14-planning: A call of an interface puts into the code part an implementation that names its `interface_file` and `interface_line` in another area
#[test]
fn an_implementation_of_an_interface_of_another_area_joins() {
    let (mut world, evaluator, cutoff) = rules_of_a_library();
    let worker = world.area("worker");
    worker.unit("slice", "RunSchedule");
    worker.refer_into("RunSchedule", &evaluator);
    world.check("worker-tests", SCHEDULES, "ScheduleTests", Uses { units: &["RunSchedule"], ..Uses::default() });
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &cutoff), checks(&[SCHEDULES]));
}

// behavior-alpha-14-planning: An implementation in `worker` of an interface of `Payouts.Domain` is an input also of a Check of `api` that reaches the caller
#[test]
fn an_implementation_in_worker_is_an_input_of_a_check_of_api() {
    let (mut world, evaluator, cutoff) = rules_of_a_library();
    world.area("api").refer_into("ApprovePayout", &evaluator);
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &cutoff), checks(&[APPROVES]));
}

// behavior-alpha-14-planning: Global code that calls a member of a discovery interface does not bring the slices into every Check
#[test]
fn a_discovery_interface_is_not_followed() {
    let mut world = World::payouts();
    let api = world.area("api");
    api.unit("shared", "IEndpoint");
    api.unit("start-up", "Program");
    api.call("Program", "IEndpoint", "Map");
    api.implement("ApprovePayout", "IEndpoint", &["Map"]);
    api.implement("RefundPayout", "IEndpoint", &["Map"]);
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, "api/slices/RefundPayout.txt"), checks(&[REFUNDS]));
}

// Registering references

// behavior-alpha-14-planning: An edit of a slice that global code reaches only through a registering reference does not owe every Check that starts the service
#[test]
fn a_registered_slice_does_not_join_every_check() {
    let mut world = World::payouts();
    let api = world.area("api");
    let cancel = api.slice("CancelPayout", "POST /api/payouts/{id}/cancel");
    api.unit("start-up", "Program");
    api.register("Program", "CancelPayout");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &cancel), checks(&[]));
}

// behavior-alpha-14-planning: A router that global code adds under a prefix with a registering reference is not global code
#[test]
fn a_registered_router_is_not_global_code() {
    let mut world = World::payouts();
    let api = world.area("api");
    let routes = api.unit("router", "RefundRoutes");
    api.unit("start-up", "Program");
    api.register("Program", "RefundRoutes");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &routes), checks(&[]));
}

// behavior-alpha-14-planning: A test that calls the offer of a registered handler still has that handler in its Check's inputs
#[test]
fn a_registered_handler_that_a_test_calls_is_still_an_input() {
    let mut world = World::payouts();
    let api = world.area("api");
    api.unit("start-up", "Program");
    api.register("Program", "RefundPayout");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, "api/slices/RefundPayout.txt"), checks(&[REFUNDS]));
}

// Reached with

/// `PayoutEvents` calls the handler interface, and `NotifyFinance` implements it for the type
/// argument that the caller of this function writes under `reached_with`.
fn payout_events(api: &mut Code) -> String {
    api.unit("shared", "IPayoutEventHandler");
    api.unit("shared", "PayoutEvents");
    api.call("PayoutEvents", "IPayoutEventHandler", "Handle");
    let handler = api.unit("handler", "NotifyFinance");
    api.implement("NotifyFinance", "IPayoutEventHandler", &["Handle"]);
    handler
}

// behavior-alpha-14-planning: A Check whose code part holds an event's type holds the handler that names it under `reached_with`
#[test]
fn a_held_event_type_brings_its_handler() {
    let mut world = World::payouts();
    let api = world.area("api");
    let handler = payout_events(api);
    api.unit("event", "PayoutApproved");
    api.reached_with("NotifyFinance", &[json!("PayoutApproved")]);
    api.name_only("ApprovePayout", "PayoutApproved");
    api.call("ApprovePayout", "PayoutEvents", "Publish");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &handler), checks(&[APPROVES]));
}

// behavior-alpha-14-planning: A Check that holds only the caller of the handler interface does not hold every handler
#[test]
fn the_caller_of_the_handler_interface_holds_no_handler() {
    let mut world = World::payouts();
    let api = world.area("api");
    let handler = payout_events(api);
    api.unit("event", "PayoutApproved");
    api.reached_with("NotifyFinance", &[json!("PayoutApproved")]);
    api.call("RefundPayout", "PayoutEvents", "Publish");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &handler), checks(&[]));
}

// behavior-alpha-14-planning: A `reached_with` type argument of another area, written as a file and a line, brings the unit that names it into the Check of the unit at that place
#[test]
fn a_type_argument_of_another_area_brings_its_handler() {
    let mut world = World::payouts();
    let event = world.area("domain").unit("event", "PayoutScheduled");
    let api = world.area("api");
    let handler = payout_events(api);
    api.reached_with("NotifyFinance", &[json!({ "file": event, "line": 6 })]);
    api.refer_into("ApprovePayout", &event);
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &handler), checks(&[APPROVES]));
}

// behavior-alpha-14-planning: A call of an interface of a code role puts no implementation of the role test or apparatus into the code part
#[test]
fn a_fake_of_an_interface_of_code_does_not_join() {
    let mut world = World::payouts();
    let api = world.area("api");
    api.unit("shared", "IBankClient");
    api.call("ApprovePayout", "IBankClient", "Send");
    let fake = api.unit("harness", "FakeBank");
    api.implement("FakeBank", "IBankClient", &["Send"]);
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &fake), checks(&[]));
}

// Members counted by use

/// `ApprovePayout` names the payouts member of a context that counts its members by use.
fn payouts_context() -> (World, String, String) {
    let mut world = World::payouts();
    let api = world.area("api");
    api.unit("context", "PayoutsDbContext");
    let payout = api.unit("entity", "Payout");
    let limit = api.unit("entity", "PayoutLimit");
    api.property("PayoutsDbContext", "Payout", "Payouts");
    api.property("PayoutsDbContext", "PayoutLimit", "PayoutLimits");
    api.call("ApprovePayout", "PayoutsDbContext", "Payouts");
    (world, payout, limit)
}

// behavior-alpha-14-planning: With a kind that counts members by use, a slice that names only the payouts member of the context has `Payout` among its inputs and not `PayoutLimit`
#[test]
fn a_member_counted_by_use_brings_its_entity() {
    let (world, payout, _) = payouts_context();
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &payout), checks(&[APPROVES]));
}

// behavior-alpha-14-planning: With a kind that counts members by use, a slice that names only the payouts member of the context has `Payout` among its inputs and not `PayoutLimit`
#[test]
fn a_member_counted_by_use_leaves_out_the_other_entities() {
    let (world, _, limit) = payouts_context();
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &limit), checks(&[]));
}

// behavior-alpha-14-planning: Counting by use leaves structure lint's findings on such a reference as they were
#[test]
fn structure_lint_still_sees_a_member_that_no_slice_names() {
    let (mut world, ..) = payouts_context();
    world.area("api").rules = "\n[[rule]]\nid = \"a-context-names-no-entity\"\nlevel = \"warn\"\nsays = \"A context names no entity.\"\nforbidden = { reference = { from = { kind = \"context\" }, to = { kind = \"entity\" } } }\n".to_string();
    let repo = world.write();
    let output = repo.azimuth(&["structure", "lint", "--json"]);
    let document = output.json();
    let found = document["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("no findings list: {}", output.text()))
        .iter()
        .filter(|finding| finding["rule"] == "a-context-names-no-entity")
        .count();
    assert_eq!(found, 2, "{document:#}");
}

// The schema

// behavior-alpha-14-planning: An edit of a unit of the schema, such as a new migration, owes every Check whose suite starts that component, also one whose tests reach no table
#[test]
fn a_migration_owes_every_check_that_starts_the_component() {
    let mut world = World::payouts();
    let migration = world.area("api").unit("migration", "AddPayoutColumn");
    let repo = world.kept();
    assert_eq!(owed_after(&repo, &migration), checks(&[API_GUARD, APPROVES, REFUNDS]));
}

// Setups and start tasks

/// `PayoutsSetup` with `PayoutService`, which `ApprovePayout` references and the setup references.
fn payouts_setup() -> (World, String) {
    let mut world = World::payouts();
    let api = world.area("api");
    api.unit("shared", "PayoutService");
    api.refer("ApprovePayout", "PayoutService");
    let setup = api.unit("setup", "PayoutsSetup");
    api.refer("PayoutsSetup", "PayoutService");
    (world, setup)
}

// behavior-alpha-14-planning: A setup joins a Check whose code part holds a unit that the setup references directly
#[test]
fn a_setup_joins_the_check_that_holds_what_it_uses() {
    let (world, setup) = payouts_setup();
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &setup), checks(&[APPROVES]));
}

// behavior-alpha-14-planning: An edit of a unit that a joined setup registers, and that the Check does not reach, leaves the Check kept
#[test]
fn a_joined_setup_does_not_bring_what_else_it_registers() {
    let (mut world, _) = payouts_setup();
    let api = world.area("api");
    let refunds = api.unit("shared", "RefundService");
    api.register("PayoutsSetup", "RefundService");
    api.refer("RefundPayout", "RefundService");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &refunds), checks(&[REFUNDS]));
}

// behavior-alpha-14-planning: A setup that references only global units of a Check's code part does not join it
#[test]
fn a_setup_that_uses_only_global_units_joins_nothing() {
    let mut world = World::payouts();
    let api = world.area("api");
    api.unit("start-up", "Clock");
    let setup = api.unit("setup", "ClockSetup");
    api.refer("ClockSetup", "Clock");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &setup), checks(&[]));
}

// behavior-alpha-14-planning: A registering reference of a setup counts as a use, so a setup that registers a handler joins the Check that holds the handler
#[test]
fn a_setup_joins_the_check_that_holds_the_handler_it_registers() {
    let mut world = World::payouts();
    let api = world.area("api");
    let setup = api.unit("setup", "RefundsRouter");
    api.register("RefundsRouter", "RefundPayout");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &setup), checks(&[REFUNDS]));
}

// behavior-alpha-14-planning: An edit of a setup that start-up calls owes only the Checks whose code part holds a unit that the setup uses directly
#[test]
fn a_setup_that_start_up_calls_is_not_global_code() {
    let (mut world, setup) = payouts_setup();
    let api = world.area("api");
    api.unit("start-up", "Program");
    api.call("Program", "PayoutsSetup", "AddPayouts");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &setup), checks(&[APPROVES]));
}

// behavior-alpha-14-planning: An edit of a slice whose services only such a setup registers owes no Check that does not reach the slice
#[test]
fn the_slices_of_a_setup_that_start_up_calls_do_not_join_every_check() {
    let (mut world, _) = payouts_setup();
    let api = world.area("api");
    let cancel = api.slice("CancelPayout", "POST /api/payouts/{id}/cancel");
    api.unit("start-up", "Program");
    api.call("Program", "PayoutsSetup", "AddPayouts");
    api.register("PayoutsSetup", "CancelPayout");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &cancel), checks(&[]));
}

/// The setup with a start task, `PayoutLimitSeeder`, which uses `LimitTable`, a unit that
/// `RefundPayout` references too.
fn setup_with_a_start_task() -> (World, String, String) {
    let (mut world, setup) = payouts_setup();
    let api = world.area("api");
    let seeder = api.unit("setup", "PayoutLimitSeeder");
    api.refer("PayoutsSetup", "PayoutLimitSeeder");
    api.unit("shared", "LimitTable");
    api.refer("PayoutLimitSeeder", "LimitTable");
    api.refer("RefundPayout", "LimitTable");
    api.slice("CreatePayout", CREATE_ROUTE);
    world.check("api-tests", CREATES, "CreateTests", Uses { needs: &["api: POST /api/payouts"], ..Uses::default() });
    (world, setup, seeder)
}

// behavior-alpha-14-planning: A unit of the role setup that a setup references is a start task of that setup
#[test]
fn a_setup_that_a_setup_references_is_its_start_task() {
    let (mut world, _) = payouts_setup();
    let api = world.area("api");
    let seeder = api.unit("setup", "PayoutLimitSeeder");
    api.refer("PayoutsSetup", "PayoutLimitSeeder");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &seeder), checks(&[APPROVES]));
}

// behavior-alpha-14-planning: A Check whose code part holds a unit that a start task uses directly holds the start task and its setup
#[test]
fn a_check_that_holds_what_a_start_task_uses_holds_the_start_task() {
    let (world, _, seeder) = setup_with_a_start_task();
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &seeder), checks(&[APPROVES, REFUNDS]));
}

// behavior-alpha-14-planning: A Check whose code part holds a unit that a start task uses directly holds the start task and its setup
#[test]
fn a_check_that_holds_what_a_start_task_uses_holds_the_setup() {
    let (world, setup, _) = setup_with_a_start_task();
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, &setup), checks(&[APPROVES, REFUNDS]));
}

// Files of several units

// behavior-alpha-14-planning: Where one file holds several units, an edit of the file owes the Checks of each
#[test]
fn a_file_of_two_units_owes_the_checks_of_both() {
    let mut world = World::payouts();
    let api = world.area("api");
    let file = "api/slices/Decisions.txt";
    api.unit_in_files("slice", "RejectPayout", &[(file, 1, 4)]);
    api.offer("RejectPayout", REJECT_ROUTE);
    api.unit_in_files("slice", "CreatePayout", &[(file, 5, 9)]);
    api.offer("CreatePayout", CREATE_ROUTE);
    world.check("api-tests", REJECTS, "RejectTests", Uses { needs: &["api: POST /api/payouts/{id}/reject"], ..Uses::default() });
    world.check("api-tests", CREATES, "CreateTests", Uses { needs: &["api: POST /api/payouts"], ..Uses::default() });
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, file), checks(&[REJECTS, CREATES]));
}

/// A partial class `RejectPayout` in two files, with a Check of its route.
fn partial_class() -> World {
    let mut world = World::payouts();
    let api = world.area("api");
    api.unit_in_files("slice", "RejectPayout", &[("api/slices/RejectPayout.txt", 1, 9), ("api/slices/RejectPayout.Log.txt", 1, 9)]);
    api.offer("RejectPayout", REJECT_ROUTE);
    world.check("api-tests", REJECTS, "RejectTests", Uses { needs: &["api: POST /api/payouts/{id}/reject"], ..Uses::default() });
    world
}

// behavior-alpha-14-planning: A partial class in two files owes its Checks after an edit of either file
#[test]
fn an_edit_of_the_first_file_of_a_partial_class_owes_its_checks() {
    let repo = partial_class().kept();
    assert_eq!(narrowed_after(&repo, "api/slices/RejectPayout.txt"), checks(&[REJECTS]));
}

// behavior-alpha-14-planning: A partial class in two files owes its Checks after an edit of either file
#[test]
fn an_edit_of_the_second_file_of_a_partial_class_owes_its_checks() {
    let repo = partial_class().kept();
    assert_eq!(narrowed_after(&repo, "api/slices/RejectPayout.Log.txt"), checks(&[REJECTS]));
}

// The components of a suite

// behavior-alpha-14-planning: Of a suite that starts only `website`, an edit of the slice of `api` whose route a page calls owes no Check
#[test]
fn a_need_on_a_component_the_suite_does_not_start_reaches_no_unit() {
    let mut world = World::payouts();
    world.with_website();
    let website = world.area("website");
    website.unit("slice", "PayoutPage");
    website.offer("PayoutPage", "GET /payouts/{id}");
    website.need("PayoutPage", "api: POST /api/payouts/{id}/approve");
    world.check("website-tests", OPENS, "PageTests", Uses { needs: &["website: GET /payouts/{id}"], ..Uses::default() });
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, "api/slices/ApprovePayout.txt"), checks(&[APPROVES]));
}

// behavior-alpha-14-planning: An edit of a global unit of a component that the suite does not start owes none of its Checks
#[test]
fn global_code_of_an_unstarted_component_owes_nothing() {
    let mut world = World::payouts();
    world.with_website();
    let layout = world.area("website").unit("start-up", "Layout");
    let repo = world.kept();
    assert_eq!(owed_after(&repo, &layout), checks(&[WEBSITE_GUARD]));
}

// Content

// behavior-alpha-14-planning: Restoring the earlier content of a reached unit keeps the Check again
#[test]
fn restoring_a_reached_unit_keeps_the_check_again() {
    let repo = World::payouts().kept();
    let file = "api/slices/ApprovePayout.txt";
    let before = repo.read(file);
    repo.append(file, "one more line\n");
    assert!(owed(&repo).contains(APPROVES));
    repo.write(file, &before);
    assert_eq!(owed(&repo), checks(&[]));
}

// Markers

// behavior-alpha-14-planning: A marker on a test method puts only what that test reaches into the Check's code part
#[test]
fn a_marker_on_a_method_holds_only_what_the_method_reaches() {
    let mut world = payouts_without_an_approve_check();
    world.area("api").slice("RejectPayout", REJECT_ROUTE);
    approve_and_reject_in_one_file(
        &mut world,
        Uses { needs: &["api: POST /api/payouts/{id}/approve"], ..Uses::default() },
        Uses { needs: &["api: POST /api/payouts/{id}/reject"], ..Uses::default() },
    );
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, "api/slices/RejectPayout.txt"), checks(&[REJECTS]));
}

/// One Check whose marker stands above both tests of a test file, in no entry of `tests`.
fn payouts_with_a_marked_group(unit: &str) -> World {
    let mut world = World::payouts();
    world.area("api").slice("RejectPayout", REJECT_ROUTE);
    world.area("api").slice("CancelPayout", "POST /api/payouts/{id}/cancel");
    world.checks.push((REJECTS.to_string(), "api-tests".to_string()));
    let text = format!("# Check: {REJECTS}\ntest: {REJECTS}-first\noutcome: passed\ntest: {REJECTS}-second\noutcome: passed\n");
    world.test_file(
        "api-tests",
        unit,
        &text,
        &[
            (2, 3, Uses { needs: &["api: POST /api/payouts/{id}/reject"], ..Uses::default() }),
            (4, 5, Uses { needs: &["api: POST /api/payouts/{id}/cancel"], ..Uses::default() }),
        ],
    );
    world
}

// behavior-alpha-14-planning: A marker on a test class puts what every test of the class reaches into the Check's code part
#[test]
fn a_marker_on_a_class_holds_what_every_test_of_the_class_reaches() {
    let repo = payouts_with_a_marked_group("RejectTests").kept();
    assert_eq!(narrowed_after(&repo, "api/slices/CancelPayout.txt"), checks(&[REJECTS]));
}

// behavior-alpha-14-planning: A marker on a Rust test module puts what every test of the module reaches into the Check's code part
#[test]
fn a_marker_on_a_module_holds_what_every_test_of_the_module_reaches() {
    let repo = payouts_with_a_marked_group("payouts::reject_payout::tests").kept();
    assert_eq!(narrowed_after(&repo, "api/slices/CancelPayout.txt"), checks(&[REJECTS]));
}

// Narrowing

// behavior-alpha-14-planning: A suite whose graph holds a test under its `path` is narrowed among its Checks
#[test]
fn a_suite_that_the_graph_reads_is_narrowed() {
    let mut world = World::payouts();
    world.suite("journey-tests", "api", "journeys", &["api"]);
    world.check("journey-tests", CREATES, "Journey", Uses { needs: &["api: POST /api/payouts/{id}/refund"], ..Uses::default() });
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, "api/slices/RefundPayout.txt"), checks(&[REFUNDS, CREATES]));
}
