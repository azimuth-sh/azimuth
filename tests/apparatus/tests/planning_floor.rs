//! Step 30 of docs/increments/alpha-14-planning.md: the floor of a suite. The builder is
//! `test-graph-builder`, which prints the document a test wrote.
//!
//! Each test keeps every Check by one run, changes one thing and reads which Checks are owed. Every
//! Check is narrowed, and `PayoutExport` is a unit that nothing references and no suite loads, so no
//! Check has it among its inputs and only the floor can owe a Check for it.
//!
//! The last test is a row of step 29, about a suite that no graph builder reads.

use std::collections::{BTreeMap, BTreeSet};

use azimuth_tests::*;
use serde_json::Value;

const APPROVES: &str = "approves-a-pending-payout";
const REFUNDS: &str = "refunds-a-paid-payout";
const CREATES: &str = "creates-a-payout";
const LISTS: &str = "lists-the-payouts-newest-first";
const WALKS: &str = "walks-through-a-payout";

const API_GUARD: &str = "a-api-answers";
const WORKER_GUARD: &str = "a-worker-answers";
const WEBSITE_GUARD: &str = "a-website-answers";
/// Sorts before `a-api-answers`.
const ADMIN_GUARD: &str = "a-admin-answers";

const EXPORT: &str = "api/shared/PayoutExport.txt";
const APPROVE_ROUTE: &str = "POST /api/payouts/{id}/approve";
const REFUND_ROUTE: &str = "POST /api/payouts/{id}/refund";
const APPROVE_NEED: &str = "api: POST /api/payouts/{id}/approve";
const REFUND_NEED: &str = "api: POST /api/payouts/{id}/refund";

/// Each kind with its folder and its role.
const KINDS: [(&str, &str, &str); 4] = [
    ("slice", "slices", "operation"),
    ("shared", "shared", "shared"),
    ("start-up", "root", "global"),
    ("test", "tests", "test"),
];

fn text_of_nine_lines(name: &str) -> String {
    (1..=9).map(|line| format!("{name}, line {line}\n")).collect()
}

// The graph of one area

#[derive(Default)]
struct Code {
    area: String,
    units: Vec<Value>,
    references: Vec<Value>,
    needs: Vec<Value>,
    offers: Vec<Value>,
    tests: Vec<Value>,
    /// The file of each unit, by its name.
    files: BTreeMap<String, String>,
    written: BTreeMap<String, String>,
}

impl Code {
    fn file(&self, unit: &str) -> String {
        self.files.get(unit).cloned().unwrap_or_else(|| panic!("no unit `{unit}` in `{}`", self.area))
    }

    /// A unit in its own file, `<area>/<folder of the kind>/<name>.txt`.
    fn unit(&mut self, kind: &str, name: &str) -> String {
        let folder = KINDS.iter().find(|(known, ..)| *known == kind).unwrap_or_else(|| panic!("no kind `{kind}`")).1;
        let file = format!("{}/{folder}/{name}.txt", self.area);
        self.unit_in_file(kind, name, &file, 9);
        self.written.insert(file.clone(), text_of_nine_lines(name));
        file
    }

    fn unit_in_file(&mut self, kind: &str, name: &str, file: &str, lines: u64) {
        let role = KINDS.iter().find(|(known, ..)| *known == kind).unwrap_or_else(|| panic!("no kind `{kind}`")).2;
        self.files.insert(name.to_string(), file.to_string());
        self.units.push(json!({ "name": name, "kind": kind, "role": role,
            "files": [{ "file": file, "first_line": 1, "last_line": lines }] }));
    }

    fn refer_into(&mut self, from: &str, to_file: &str) {
        let file = self.file(from);
        self.references.push(json!({ "from": from, "to_file": to_file, "to_line": 6, "member": "Run", "file": file, "line": 7 }));
    }

    /// A slice that offers a route.
    fn slice(&mut self, name: &str, route: &str) -> String {
        let file = self.unit("slice", name);
        self.offers.push(json!({ "unit": name, "kind": "route", "address": route, "file": file, "line": 4 }));
        file
    }

    fn document(&self) -> Value {
        graph_document(json!({
            "units": self.units,
            "references": self.references,
            "needs": self.needs,
            "offers": self.offers,
            "tests": self.tests,
        }))
    }
}

// The repository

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
    /// Each Check with its suite, in the order of their declarations.
    checks: Vec<(String, String)>,
    files: BTreeMap<String, String>,
}

impl World {
    fn area(&mut self, name: &str) -> &mut Code {
        if !self.areas.iter().any(|code| code.area == name) {
            self.areas.push(Code { area: name.to_string(), ..Code::default() });
        }
        self.areas.iter_mut().find(|code| code.area == name).expect("the area")
    }

    fn component(&mut self, name: &str, areas: &[&str]) {
        for area in areas {
            self.area(area);
        }
        self.components.push((name.to_string(), areas.iter().map(|area| area.to_string()).collect()));
    }

    fn suite(&mut self, name: &str, area: &str, path: &str, starts: &[&str]) {
        self.suites.push(Suite {
            name: name.to_string(),
            area: area.to_string(),
            path: path.to_string(),
            starts: starts.iter().map(|start| start.to_string()).collect(),
        });
    }

    fn declare(&mut self, suite: &str, check: &str) {
        self.checks.push((check.to_string(), suite.to_string()));
    }

    /// A test file of a suite, which is one test unit with `tests` tests. The marker stands on the
    /// first line, above every test, as on a test class. Each test needs `needs` and references
    /// `units`.
    fn test_file(&mut self, suite: &str, check: &str, unit: &str, tests: u64, needs: &[&str], units: &[&str]) {
        let (area, path) = self
            .suites
            .iter()
            .find(|known| known.name == suite)
            .map(|known| (known.area.clone(), known.path.clone()))
            .unwrap_or_else(|| panic!("no suite `{suite}`"));
        let file = format!("{path}/{unit}.test");
        let mut text = format!("# Check: {check}\n");
        for test in 1..=tests {
            text.push_str(&format!("test: {check} {unit} {test}\noutcome: passed\n"));
        }
        let code = self.area(&area);
        code.unit_in_file("test", unit, &file, 1 + 2 * tests);
        for test in 1..=tests {
            let first_line = 2 * test;
            let mut references = Vec::new();
            for to in units {
                references.push(json!({ "to": to, "member": "Run" }));
                code.references.push(json!({ "from": unit, "to": to, "member": "Run", "file": file, "line": first_line }));
            }
            for address in needs {
                code.needs.push(json!({ "unit": unit, "kind": "route", "address": address, "file": file, "line": first_line }));
            }
            code.tests.push(json!({ "unit": unit, "file": file, "first_line": first_line, "last_line": first_line + 1,
                "references": references, "needs": needs, "unread": [] }));
        }
        self.files.insert(file, text);
    }

    /// A Check with one test in a file of its own.
    fn check(&mut self, suite: &str, check: &str, unit: &str, needs: &[&str]) {
        self.declare(suite, check);
        self.test_file(suite, check, unit, 1, needs, &[]);
    }

    /// Marks the test file for one more Check, so that the Check has no file of its own. The new
    /// marker is the last line, which no test holds.
    fn mark_also(&mut self, suite: &str, check: &str, area: &str, file: &str) {
        self.declare(suite, check);
        let text = self.files.get_mut(file).unwrap_or_else(|| panic!("no test file `{file}`"));
        text.push_str(&format!("# Check: {check}\n"));
        let lines = text.lines().count();
        let code = self.area(area);
        let unit = code.units.iter_mut().find(|unit| unit["files"][0]["file"] == file).expect("the test unit");
        unit["files"][0]["last_line"] = lines.into();
    }

    /// The component `api` with the slices `ApprovePayout` and `RefundPayout` and the suite
    /// `api-tests`, which has no Check yet.
    fn api() -> World {
        let mut world = World::default();
        world.component("api", &["api"]);
        let api = world.area("api");
        api.slice("ApprovePayout", APPROVE_ROUTE);
        api.slice("RefundPayout", REFUND_ROUTE);
        world.suite("api-tests", "api", "api/tests", &["api"]);
        world
    }

    /// `api` with a Check of each slice and the guard, each of one test. The guard is the floor
    /// Check: it sorts first.
    fn payouts() -> World {
        let mut world = World::api();
        world.check("api-tests", API_GUARD, "ApiAnswers", &[]);
        world.check("api-tests", APPROVES, "ApproveTests", &[APPROVE_NEED]);
        world.check("api-tests", REFUNDS, "RefundTests", &[REFUND_NEED]);
        world
    }

    /// The payouts with the unit that nothing references.
    fn exporting() -> World {
        let mut world = World::payouts();
        world.area("api").unit("shared", "PayoutExport");
        world
    }

    /// Adds the component, with the area of its name, and its suite with the guard.
    fn with_component_and_suite(&mut self, component: &str, guard: &str, unit: &str) {
        let suite = format!("{component}-tests");
        self.component(component, &[component]);
        self.suite(&suite, component, &format!("{component}/tests"), &[component]);
        self.check(&suite, guard, unit, &[]);
    }

    /// Writes the whole project into the repository and commits it. A file that the project no
    /// longer has stays, so a test removes it.
    fn write_into(&self, repo: &Repo) {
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
            repository.push_str(&format!("profile = \"azimuth/structure/{area}.toml\"\n"));
            for (file, text) in &code.written {
                repo.write(file, text);
            }
            let graph = repo.beside(&format!("{area}.json"));
            let kinds: String = KINDS
                .into_iter()
                .map(|(kind, folder, role)| {
                    let extension = if kind == "test" { "test" } else { "txt" };
                    format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"**/{folder}/{{Name}}.{extension}\" }}\nunit_name = \"{{Name}}\"\n")
                })
                .collect();
            let builder = graph_builder_table(&format!("--document {}", graph.display()));
            repo.write(&format!("azimuth/structure/{area}.toml"), &format!("managed = [\"{area}\"]\n\n{builder}{kinds}"));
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
    }

    /// The repository after a run that keeps every Check.
    fn kept(&self) -> Repo {
        let repo = Repo::in_new_folder("payouts", "main");
        self.write_into(&repo);
        run_all(&repo);
        repo
    }
}

fn run_all(repo: &Repo) {
    let run = repo.azimuth(&["run", "--json"]);
    assert!(owed(repo).is_empty(), "not every Check is kept after the run:\n{}", run.text());
}

/// Turns the kept repository into another project: removes `removed` and writes `world`.
fn change_to(repo: &Repo, world: &World, removed: &[&str]) {
    for file in removed {
        repo.remove(file);
    }
    world.write_into(repo);
}

// What the core says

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

fn checks(ids: &[&str]) -> BTreeSet<String> {
    set_of(ids)
}

/// The lines that stand under `<part>  changed` in the text of `check show`, indented deeper.
fn files_under(text: &str, part: &str) -> Vec<String> {
    let indent = |line: &str| line.len() - line.trim_start().len();
    let mut lines = text.lines().skip_while(|line| line.split_whitespace().collect::<Vec<_>>() != [part, "changed"]);
    let Some(head) = lines.next() else {
        panic!("no line for the part `{part}`:\n{text}");
    };
    lines.take_while(|line| indent(line) > indent(head)).map(|line| line.trim().to_string()).collect()
}

// The Check that an edit owes

// behavior-alpha-14-planning: An edit of a file that a suite counts and no Check of the suite has among its inputs owes one Check of the suite
#[test]
fn an_edit_of_a_shared_unit_of_no_check_owes_one_check() {
    let repo = World::exporting().kept();
    let owed = owed_after(&repo, EXPORT);
    assert_eq!(owed.len(), 1, "{owed:?}");
}

// behavior-alpha-14-planning: An edit of a file that a suite counts and no Check of the suite has among its inputs owes one Check of the suite
#[test]
fn an_edit_of_a_slice_of_no_check_owes_one_check() {
    let mut world = World::payouts();
    let slice = world.area("api").slice("GetPayout", "GET /api/payouts/{id}");
    let repo = world.kept();
    let owed = owed_after(&repo, &slice);
    assert_eq!(owed.len(), 1, "{owed:?}");
}

// behavior-alpha-14-planning: The Check it owes is the one with the fewest tests
#[test]
fn the_owed_check_is_the_one_with_the_fewest_tests() {
    let mut world = World::api();
    world.area("api").unit("shared", "PayoutExport");
    world.declare("api-tests", APPROVES);
    world.test_file("api-tests", APPROVES, "ApproveTests", 3, &[APPROVE_NEED], &[]);
    world.declare("api-tests", CREATES);
    world.test_file("api-tests", CREATES, "CreateTests", 2, &[], &[]);
    world.check("api-tests", REFUNDS, "RefundTests", &[REFUND_NEED]);
    let repo = world.kept();
    assert_eq!(owed_after(&repo, EXPORT), checks(&[REFUNDS]));
}

// behavior-alpha-14-planning: Between two Checks with the same number of tests, the one whose id sorts first is the floor Check
#[test]
fn between_equal_counts_the_first_id_is_the_floor_check() {
    let mut world = World::api();
    world.area("api").unit("shared", "PayoutExport");
    world.declare("api-tests", APPROVES);
    world.test_file("api-tests", APPROVES, "ApproveTests", 2, &[APPROVE_NEED], &[]);
    // Declared before the Check whose id sorts before it.
    world.check("api-tests", REFUNDS, "RefundTests", &[REFUND_NEED]);
    world.check("api-tests", CREATES, "CreateTests", &[]);
    let repo = world.kept();
    assert_eq!(owed_after(&repo, EXPORT), checks(&[CREATES]));
}

// The number of tests

// behavior-alpha-14-planning: A Check marked on a class of three tests counts three tests for the floor
#[test]
fn a_class_of_three_tests_counts_three() {
    let mut world = World::api();
    world.area("api").unit("shared", "PayoutExport");
    world.declare("api-tests", APPROVES);
    world.test_file("api-tests", APPROVES, "ApproveTests", 3, &[APPROVE_NEED], &[]);
    // Two tests under two markers: more markers than the class has, and fewer tests.
    world.check("api-tests", REFUNDS, "RefundTests", &[REFUND_NEED]);
    world.test_file("api-tests", REFUNDS, "RefundAgainTests", 1, &[REFUND_NEED], &[]);
    let repo = world.kept();
    assert_eq!(owed_after(&repo, EXPORT), checks(&[REFUNDS]));
}

// The part

// behavior-alpha-14-planning: `azimuth check show` of the floor Check names the part `floor`
#[test]
fn the_floor_check_names_the_floor_part_as_changed() {
    let repo = World::exporting().kept();
    repo.append(EXPORT, "one more line\n");
    assert_eq!(parts_changed_set(&repo.check_show(API_GUARD)), set_of(&["floor"]));
}

// behavior-alpha-14-planning: `azimuth check show` of the floor Check names the part `floor`
#[test]
fn check_show_names_the_file_under_the_floor_part() {
    let repo = World::exporting().kept();
    repo.append(EXPORT, "one more line\n");
    let output = repo.azimuth(&["check", "show", API_GUARD]);
    output.expect_status(0);
    assert_eq!(files_under(&output.stdout, "floor"), vec![EXPORT.to_string()], "{}", output.stdout);
}

// behavior-alpha-14-planning: No other Check of the suite has a `floor` part
#[test]
fn only_the_floor_check_stores_a_floor_part() {
    let repo = World::exporting().kept();
    let with_floor: BTreeSet<String> = [API_GUARD, APPROVES, REFUNDS]
        .into_iter()
        .filter(|check| !repo.result_of(check)["body"]["parts"]["floor"].is_null())
        .map(str::to_string)
        .collect();
    assert_eq!(with_floor, checks(&[API_GUARD]));
}

// behavior-alpha-14-planning: An edit that owes another Check of the suite, through its inputs, leaves the floor Check kept
#[test]
fn guard_an_edit_of_a_slice_of_another_check_leaves_the_floor_check_kept() {
    let repo = World::exporting().kept();
    assert_eq!(owed_after(&repo, "api/slices/RefundPayout.txt"), checks(&[REFUNDS]));
}

// behavior-alpha-14-planning: An edit that owes another Check of the suite, through its inputs, leaves the floor Check kept
#[test]
fn guard_an_edit_of_a_test_file_of_another_check_leaves_the_floor_check_kept() {
    let repo = World::exporting().kept();
    assert_eq!(owed_after(&repo, "api/tests/RefundTests.test"), checks(&[REFUNDS]));
}

// The suites that count a file

// behavior-alpha-14-planning: A suite that the edit does not touch owes nothing, such as `website-tests` after an edit of `Common/PayoutExport`
#[test]
fn guard_a_suite_that_the_edit_does_not_touch_owes_nothing() {
    let mut world = World::exporting();
    world.with_component_and_suite("website", WEBSITE_GUARD, "WebsiteAnswers");
    let repo = world.kept();
    let owed = owed_after(&repo, EXPORT);
    assert!(!owed.contains(WEBSITE_GUARD), "{owed:?}");
}

// behavior-alpha-14-planning: A suite that the edit does not touch owes nothing, such as `website-tests` after an edit of `Common/PayoutExport`
#[test]
fn an_edit_in_the_website_owes_its_floor_check_and_none_of_api() {
    let mut world = World::payouts();
    world.with_component_and_suite("website", WEBSITE_GUARD, "WebsiteAnswers");
    let export = world.area("website").unit("shared", "PayoutExport");
    let repo = world.kept();
    assert_eq!(owed_after(&repo, &export), checks(&[WEBSITE_GUARD]));
}

// behavior-alpha-14-planning: An edit of a unit that nothing references and no suite loads owes the floor Check of the suites that use its area
#[test]
fn every_suite_that_uses_the_area_owes_its_floor_check() {
    let mut world = World::exporting();
    world.suite("api-journeys", "api", "api/journeys/tests", &["api"]);
    world.check("api-journeys", WALKS, "WalkTests", &[APPROVE_NEED]);
    let repo = world.kept();
    assert_eq!(owed_after(&repo, EXPORT), checks(&[API_GUARD, WALKS]));
}

/// `api` and `worker` with the library area `domain`: each of `callers` calls `PayoutSchedule` of
/// the library, and nothing references `PayoutExport` there.
fn payouts_with_a_library(callers: &[(&str, &str)]) -> (World, String) {
    let mut world = World::payouts();
    world.with_component_and_suite("worker", WORKER_GUARD, "WorkerAnswers");
    let domain = world.area("domain");
    let schedule = domain.unit("shared", "PayoutSchedule");
    let export = domain.unit("shared", "PayoutExport");
    for (area, unit) in callers {
        let code = world.area(area);
        if !code.files.contains_key(*unit) {
            code.unit("slice", unit);
        }
        code.refer_into(unit, &schedule);
    }
    (world, export)
}

// behavior-alpha-14-planning: The files that a suite counts include the files of each library area it uses
#[test]
fn the_suite_that_reaches_a_library_counts_its_files() {
    let (world, export) = payouts_with_a_library(&[("worker", "RunSchedule")]);
    let repo = world.kept();
    assert_eq!(owed_after(&repo, &export), checks(&[WORKER_GUARD]));
}

// behavior-alpha-14-planning: An edit of a unit that nothing references and no suite loads owes the floor Check of the suites that use its area
#[test]
fn a_library_unit_that_nothing_references_owes_the_floor_check_of_each_suite_that_reaches_it() {
    let (world, export) = payouts_with_a_library(&[("api", "ApprovePayout"), ("worker", "RunSchedule")]);
    let repo = world.kept();
    assert_eq!(owed_after(&repo, &export), checks(&[API_GUARD, WORKER_GUARD]));
}

// Adding and removing a Check

/// The payouts with a Check that references `PayoutExport`, which until then no Check has.
fn payouts_with_a_listing_check() -> World {
    let mut world = World::exporting();
    world.declare("api-tests", LISTS);
    world.test_file("api-tests", LISTS, "ListTests", 1, &[], &["PayoutExport"]);
    world
}

// behavior-alpha-14-planning: Adding a Check to the suite owes the floor Check once
#[test]
fn an_added_check_owes_the_floor_check() {
    let repo = World::exporting().kept();
    change_to(&repo, &payouts_with_a_listing_check(), &[]);
    assert_eq!(owed(&repo), checks(&[API_GUARD, LISTS]));
}

// behavior-alpha-14-planning: Adding a Check to the suite owes the floor Check once
#[test]
fn guard_one_run_after_an_added_check_keeps_the_floor_check() {
    let repo = World::exporting().kept();
    change_to(&repo, &payouts_with_a_listing_check(), &[]);
    run_all(&repo);
}

/// The payouts without the Check of the refund and without its test.
fn payouts_without_the_refund_check() -> World {
    let mut world = World::api();
    world.area("api").unit("shared", "PayoutExport");
    world.check("api-tests", API_GUARD, "ApiAnswers", &[]);
    world.check("api-tests", APPROVES, "ApproveTests", &[APPROVE_NEED]);
    world
}

// behavior-alpha-14-planning: Removing a Check from the suite owes the floor Check once
#[test]
fn a_removed_check_owes_the_floor_check() {
    let repo = World::exporting().kept();
    change_to(&repo, &payouts_without_the_refund_check(), &["api/tests/RefundTests.test"]);
    assert_eq!(owed(&repo), checks(&[API_GUARD]));
}

// behavior-alpha-14-planning: Removing a Check from the suite owes the floor Check once
#[test]
fn guard_one_run_after_a_removed_check_keeps_the_floor_check() {
    let repo = World::exporting().kept();
    change_to(&repo, &payouts_without_the_refund_check(), &["api/tests/RefundTests.test"]);
    run_all(&repo);
}

// behavior-alpha-14-planning: Adding a Check that covers no new file still owes the floor Check once
#[test]
fn a_check_added_to_a_file_of_another_check_owes_the_floor_check() {
    let repo = World::exporting().kept();
    let mut world = World::exporting();
    world.mark_also("api-tests", LISTS, "api", "api/tests/RefundTests.test");
    change_to(&repo, &world, &[]);
    // The refund Check is owed for its edited test file.
    assert_eq!(owed(&repo), checks(&[API_GUARD, REFUNDS, LISTS]));
}

/// `api` with the refund Check of one test and the approval Check, whose id sorts first, of one
/// test or, with `second`, of two tests in two files.
fn payouts_with_approval_tests(second: bool) -> World {
    let mut world = World::api();
    world.area("api").unit("shared", "PayoutExport");
    world.check("api-tests", APPROVES, "ApproveTests", &[APPROVE_NEED]);
    if second {
        world.test_file("api-tests", APPROVES, "ApproveAgainTests", 1, &[APPROVE_NEED], &[]);
    }
    world.check("api-tests", REFUNDS, "RefundTests", &[REFUND_NEED]);
    world
}

// behavior-alpha-14-planning: When another Check becomes the floor Check, the earlier floor Check is owed once too
#[test]
fn the_check_that_stops_being_the_floor_check_is_owed() {
    let repo = payouts_with_approval_tests(true).kept();
    change_to(&repo, &payouts_with_approval_tests(false), &["api/tests/ApproveAgainTests.test"]);
    // Nothing of the refund Check changed but the floor part that leaves it.
    assert_eq!(owed(&repo), checks(&[APPROVES, REFUNDS]));
}

// behavior-alpha-14-planning: When another Check becomes the floor Check, the earlier floor Check is owed once too
#[test]
fn a_check_that_takes_the_floor_owes_the_earlier_floor_check() {
    let repo = World::exporting().kept();
    let mut world = World::exporting();
    world.check("api-tests", ADMIN_GUARD, "AdminAnswers", &[]);
    change_to(&repo, &world, &[]);
    assert_eq!(owed(&repo), checks(&[API_GUARD, ADMIN_GUARD]));
}

// behavior-alpha-14-planning: When another Check becomes the floor Check, the earlier floor Check is owed once too
#[test]
fn guard_one_run_after_the_floor_check_moves_keeps_both() {
    let repo = payouts_with_approval_tests(true).kept();
    change_to(&repo, &payouts_with_approval_tests(false), &["api/tests/ApproveAgainTests.test"]);
    run_all(&repo);
}

// A suite that no graph builder reads, in a repository without the project file

// behavior-alpha-14-planning: An edit of a suite's own entry owes every Check of a suite that no graph builder reads, also where the suite lies in a repository that does not hold the project file
#[test]
fn an_edit_of_the_entry_of_an_unread_suite_in_another_repository_owes_its_check() {
    let workspace = Workspace::new();
    workspace.model.azimuth(&["run", "--json"]);
    workspace.cli.azimuth(&["run", "--json"]);
    assert_eq!(owed(&workspace.cli), checks(&[]), "not every Check is kept after the runs");
    // `starts = []` changes the entry of `cli-checks` and nothing else.
    let entry = "path = \"suites/cli-checks\"\n";
    workspace.model.replace(PROJECT_FILE, entry, &format!("{entry}starts = []\n"));
    workspace.model.commit_all("the entry of cli-checks changes");
    // The Check of `api-checks` lies beside the project file, so the edit is among its files.
    let owed = owed(&workspace.cli);
    assert!(owed.contains(CLI_SHOWS_A_PAYOUT), "{owed:?}");
}

// The model and the project file

// behavior-alpha-14-planning: An edit of a file of the area `model` or of the project file owes no floor Check
#[test]
fn guard_an_edit_of_a_requirements_prose_in_the_model_owes_no_check() {
    let repo = Repo::in_new_folder("payouts", "main");
    World::exporting().write_into(&repo);
    // A Requirement that no Check verifies, so its prose is in no claim.
    let intent = "azimuth/capabilities/refunds/intent.md";
    repo.write(intent, "# Refunds\n\nA refund returns a payout.\n\n### Requirement: refunds-are-recorded\nA refund is recorded.\nReason: an unrecorded refund cannot be explained later.\n");
    repo.commit_all("a requirement of refunds");
    run_all(&repo);
    repo.replace(intent, "A refund is recorded.", "Each refund is recorded.");
    assert_eq!(owed(&repo), checks(&[]));
}

// behavior-alpha-14-planning: An edit of a file of the area `model` or of the project file owes no floor Check
#[test]
fn guard_an_unused_facility_in_the_project_file_owes_no_check() {
    let repo = World::exporting().kept();
    repo.append(PROJECT_FILE, "\n[[facility]]\nname = \"shelf-scanner\"\nproof = \"facility-probe absent\"\n");
    assert_eq!(owed(&repo), checks(&[]));
}

// behavior-alpha-14-planning: An edit of a file of the area `model` or of the project file owes no floor Check
#[test]
fn guard_declaring_the_checks_in_another_order_owes_no_check() {
    let repo = World::exporting().kept();
    let mut world = World::exporting();
    // The floor part holds the Check ids sorted, so their order in the model is not in it.
    world.checks.reverse();
    change_to(&repo, &world, &[]);
    assert_eq!(owed(&repo), checks(&[]));
}
