//! Step 29 of docs/increments/alpha-14-planning.md: the parts of a fingerprint under `parts-2`. The
//! builder is `test-graph-builder`, which prints the document a test wrote.
//!
//! Each test keeps every Check by one run, changes one thing and reads the parts from a stored
//! result or from `azimuth check show`. Every suite has a Check, `a-<component>-answers`, whose one
//! test uses nothing and whose id sorts first. It is the floor Check of its suite, so the parts a
//! test reads are those of another Check.

use std::collections::{BTreeMap, BTreeSet};

use azimuth_tests::*;
use serde_json::Value;

const APPROVES: &str = "approves-a-pending-payout";
const REFUNDS: &str = "refunds-a-paid-payout";
const REJECTS: &str = "rejects-a-pending-payout";
const CREATES: &str = "creates-a-payout";
const SCHEDULES: &str = "schedules-a-payout";
const OPENS: &str = "opens-the-page-of-a-payout";
const CLI_LISTS: &str = "lists-the-payouts";

const API_GUARD: &str = "a-api-answers";
const WORKER_GUARD: &str = "a-worker-answers";
const WEBSITE_GUARD: &str = "a-website-answers";

const API_CHECKS: [&str; 3] = [API_GUARD, APPROVES, REFUNDS];

const SLICE: &str = "api/slices/ApprovePayout.txt";
const POLICY: &str = "api/policy/ApprovalPolicy.txt";
const APPROVE_PROFILE: &str = "azimuth/structure/api.toml";
const CONCERN: &str = "azimuth/structure/concern.toml";
const NO_BUILDER: &str = "no builder reads this suite";
const CHANGED_SCHEME: &str = "method changed: `parts-1` became `parts-2`";

const NARROWED_PARTS: [&str; 8] = ["claim", "tests", "operation", "helpers", "global", "other", "environment", "method"];

/// Each kind with its folder, its role and its further lines.
const KINDS: [(&str, &str, &str, &str); 8] = [
    ("slice", "slices", "operation", ""),
    ("shared", "shared", "shared", ""),
    ("policy", "policy", "private", ""),
    ("start-up", "root", "global", ""),
    ("setup", "setup", "setup", ""),
    ("harness", "harness", "apparatus", ""),
    ("test", "tests", "test", ""),
    ("migration", "migrations", "global", "schema = true\n"),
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
    unreadable: Vec<Value>,
    /// The file of each unit, by its name.
    files: BTreeMap<String, String>,
    written: BTreeMap<String, String>,
    profiled: bool,
}

impl Code {
    fn file(&self, unit: &str) -> String {
        self.files.get(unit).cloned().unwrap_or_else(|| panic!("no unit `{unit}` in `{}`", self.area))
    }

    /// A unit in its own file, `<area>/<folder of the kind>/<name>.txt`.
    fn unit(&mut self, kind: &str, name: &str) -> String {
        let folder = KINDS.iter().find(|(known, ..)| *known == kind).unwrap_or_else(|| panic!("no kind `{kind}`")).1;
        let file = format!("{}/{folder}/{name}.txt", self.area);
        self.unit_in_files(kind, name, &[(&file, 1, 9)]);
        file
    }

    fn unit_in_files(&mut self, kind: &str, name: &str, files: &[(&str, u64, u64)]) {
        let role = KINDS.iter().find(|(known, ..)| *known == kind).unwrap_or_else(|| panic!("no kind `{kind}`")).2;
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

    fn refer_into(&mut self, from: &str, to_file: &str) {
        let file = self.file(from);
        self.references.push(json!({ "from": from, "to_file": to_file, "to_line": 6, "member": "Run", "file": file, "line": 7 }));
    }

    /// A slice that offers a route.
    fn slice(&mut self, name: &str, route: &str) -> String {
        let file = self.unit("slice", name);
        self.offer(name, route);
        file
    }

    fn offer(&mut self, unit: &str, address: &str) {
        let file = self.file(unit);
        self.offers.push(json!({ "unit": unit, "kind": "route", "address": address, "file": file, "line": 4 }));
    }

    fn document(&self) -> Value {
        graph_document(json!({
            "units": self.units,
            "references": self.references,
            "needs": self.needs,
            "offers": self.offers,
            "tests": self.tests,
            "unreadable": self.unreadable,
        }))
    }
}

// The repository

/// What one test uses: needs as addresses with the component, and units of its area.
#[derive(Default, Clone, Copy)]
struct Uses<'a> {
    needs: &'a [&'a str],
    units: &'a [&'a str],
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

    /// A suite of an area, in the folder `<area>/tests`.
    fn suite(&mut self, name: &str, area: &str, starts: &[&str]) {
        self.suites.push(Suite {
            name: name.to_string(),
            area: area.to_string(),
            path: format!("{area}/tests"),
            starts: starts.iter().map(|start| start.to_string()).collect(),
        });
    }

    /// A Check with one test in a file of its own, which the graph holds as one test unit.
    fn check(&mut self, suite: &str, check: &str, unit: &str, uses: Uses) -> String {
        let (area, path) = self
            .suites
            .iter()
            .find(|known| known.name == suite)
            .map(|known| (known.area.clone(), known.path.clone()))
            .unwrap_or_else(|| panic!("no suite `{suite}`"));
        self.checks.push((check.to_string(), suite.to_string()));
        let file = format!("{path}/{unit}.test");
        let code = self.area(&area);
        code.unit_in_files("test", unit, &[(&file, 1, 3)]);
        code.written.remove(&file);
        let mut references = Vec::new();
        for to in uses.units {
            references.push(json!({ "to": to, "member": "Run" }));
            code.refer(unit, to);
        }
        for address in uses.needs {
            code.needs.push(json!({ "unit": unit, "kind": "route", "address": address, "file": file, "line": 2 }));
        }
        code.tests.push(json!({ "unit": unit, "file": file, "first_line": 1, "last_line": 3,
            "references": references, "needs": uses.needs, "unread": [] }));
        self.files.insert(file.clone(), format!("# Check: {check}\ntest: {check}\noutcome: passed\n"));
        file
    }

    /// The component `api` with the slices `ApprovePayout`, which references `ApprovalPolicy`, and
    /// `RefundPayout`, and a suite with a Check of each and the guard.
    fn payouts() -> World {
        let mut world = World::default();
        world.component("api", &["api"]);
        let api = world.area("api");
        api.slice("ApprovePayout", "POST /api/payouts/{id}/approve");
        api.slice("RefundPayout", "POST /api/payouts/{id}/refund");
        api.unit("policy", "ApprovalPolicy");
        api.refer("ApprovePayout", "ApprovalPolicy");
        world.suite("api-tests", "api", &["api"]);
        world.check("api-tests", API_GUARD, "ApiAnswers", Uses::default());
        world.check("api-tests", APPROVES, "ApproveTests", Uses { needs: &["api: POST /api/payouts/{id}/approve"], ..Uses::default() });
        world.check("api-tests", REFUNDS, "RefundTests", Uses { needs: &["api: POST /api/payouts/{id}/refund"], ..Uses::default() });
        world
    }

    fn with_worker(&mut self) {
        self.component("worker", &["worker"]);
        self.suite("worker-tests", "worker", &["worker"]);
        self.check("worker-tests", WORKER_GUARD, "WorkerAnswers", Uses::default());
    }

    fn with_website(&mut self) {
        self.component("website", &["website"]);
        self.suite("website-tests", "website", &["website"]);
        self.check("website-tests", WEBSITE_GUARD, "WebsiteAnswers", Uses::default());
    }

    /// The suite `cli-tests` of `payouts-cli`, whose test no graph holds.
    fn with_unread_suite(&mut self) {
        self.component("payouts-cli", &["cli"]);
        self.area("cli").profiled = false;
        self.suite("cli-tests", "cli", &["payouts-cli"]);
        self.checks.push((CLI_LISTS.to_string(), "cli-tests".to_string()));
        self.files.insert("cli/tests/list.test".to_string(), format!("# Check: {CLI_LISTS}\ntest: {CLI_LISTS}\noutcome: passed\n"));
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
            let holds_migration = code.units.iter().any(|unit| unit["kind"] == "migration");
            let kinds: String = KINDS
                .into_iter()
                .filter(|(kind, ..)| *kind != "migration" || holds_migration)
                .map(|(kind, folder, role, lines)| {
                    let extension = if kind == "test" { "test" } else { "txt" };
                    format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"**/{folder}/{{Name}}.{extension}\" }}\nunit_name = \"{{Name}}\"\n{lines}")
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
        repo
    }

    /// The repository after a run that keeps every Check.
    fn kept(&self) -> Repo {
        kept(self.write())
    }
}

fn kept(repo: Repo) -> Repo {
    let run = repo.azimuth(&["run", "--json"]);
    assert!(owed(&repo).is_empty(), "not every Check is kept after the run:\n{}", run.text());
    repo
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

fn checks(ids: &[&str]) -> BTreeSet<String> {
    set_of(ids)
}

/// The changed parts of a Check after one line is added to a file.
fn changed_after(repo: &Repo, check: &str, file: &str) -> BTreeSet<String> {
    repo.append(file, "one more line\n");
    parts_changed_set(&repo.check_show(check))
}

fn body_of(repo: &Repo, check: &str) -> Value {
    repo.result_of(check)["body"].clone()
}

fn part_of(body: &Value, name: &str) -> String {
    body["parts"][name].as_str().unwrap_or_else(|| panic!("no part `{name}`: {body:#}")).to_string()
}

/// The digest of a part that holds no file: its name line alone.
fn empty_part(name: &str) -> String {
    format!("parts-2:{}", sha256_hex(format!("{name}\n").as_bytes()))
}

fn show_text(repo: &Repo, check: &str) -> String {
    let output = repo.azimuth(&["check", "show", check]);
    output.expect_status(0);
    output.stdout.clone()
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

/// Rewrites every result as a CLI that computes `parts-1` stored it: four parts, and the scheme
/// in each digest but that of the claim.
fn as_stored_under_parts_1(repo: &Repo) {
    repo.rewrite_records(|record| {
        if record["format"] != "result-1" {
            return;
        }
        let claim = record["body"]["parts"]["claim"].clone();
        let other = |fill: &str| format!("parts-1:{}", fill.repeat(64));
        record["body"]["parts"] = json!({ "claim": claim, "files": other("a"), "environment": other("b"), "method": other("c") });
        record["body"]["fingerprint"] = json!(other("d"));
        let method = record["body"]["method"].as_object_mut().expect("the method of a result");
        method.insert("schemes".to_string(), json!(["file-1", "parts-1", "text-1"]));
        method.remove("providers");
        method.remove("profiles");
    });
}

fn payouts_under_parts_1() -> Repo {
    let mut world = World::payouts();
    world.with_worker();
    let repo = world.kept();
    as_stored_under_parts_1(&repo);
    repo
}

const EVERY_PAYOUTS_CHECK: [&str; 4] = [API_GUARD, APPROVES, REFUNDS, WORKER_GUARD];

fn owed_for_the_scheme(repo: &Repo) -> BTreeSet<String> {
    status_checks(&repo.status_json())
        .into_keys()
        .filter(|check| repo.check_show(check)["detail"] == CHANGED_SCHEME)
        .collect()
}

// The parts and their digests

// behavior-alpha-14-planning: A result of a Check that a graph builder narrows stores under `parts` the digests of `claim`, `tests`, `operation`, `helpers`, `global`, `other`, `environment` and `method`
#[test]
fn a_narrowed_result_holds_the_eight_parts() {
    let repo = World::payouts().kept();
    let body = body_of(&repo, APPROVES);
    let names: BTreeSet<String> = body["parts"].as_object().expect("parts").keys().cloned().collect();
    assert_eq!(names, set_of(&NARROWED_PARTS), "{body:#}");
}

// behavior-alpha-14-planning: A digest of each part is stored with the result of a narrowed Check
#[test]
fn every_part_of_a_narrowed_result_is_a_digest() {
    let repo = World::payouts().kept();
    let body = body_of(&repo, APPROVES);
    for name in NARROWED_PARTS {
        assert!(is_digest(&part_of(&body, name)), "`{name}` is no digest: {body:#}");
    }
}

// behavior-alpha-14-planning: A fingerprint and its parts name the scheme `parts-2`
#[test]
fn a_fingerprint_and_its_parts_name_parts_2() {
    let repo = World::payouts().kept();
    let body = body_of(&repo, APPROVES);
    assert!(body["fingerprint"].as_str().is_some_and(|digest| digest.starts_with("parts-2:")), "{body:#}");
    for name in NARROWED_PARTS.into_iter().filter(|name| *name != "claim") {
        assert!(part_of(&body, name).starts_with("parts-2:"), "`{name}`: {body:#}");
    }
}

// behavior-alpha-14-planning: A part with no file is stored with the digest of its name line alone
#[test]
fn a_part_with_no_file_is_the_digest_of_its_name_line() {
    let repo = World::payouts().kept();
    assert_eq!(part_of(&body_of(&repo, APPROVES), "global"), empty_part("global"));
}

// behavior-alpha-14-planning: The fingerprint of a narrowed Check combines one line for each part in the order of `parts-2`
#[test]
fn the_fingerprint_combines_one_line_for_each_part_in_order() {
    let repo = World::payouts().kept();
    let body = body_of(&repo, APPROVES);
    let lines: String = NARROWED_PARTS.iter().map(|name| format!("{name} {}\n", part_of(&body, name))).collect();
    assert_eq!(body["fingerprint"], json!(format!("parts-2:{}", sha256_hex(lines.as_bytes()))), "{body:#}");
}

// behavior-alpha-14-planning: A Check that no graph builder reads keeps the parts `claim`, `files`, `environment` and `method`
#[test]
fn guard_an_unread_suite_keeps_four_parts() {
    let mut world = World::payouts();
    world.with_unread_suite();
    let repo = world.kept();
    let body = body_of(&repo, CLI_LISTS);
    let names: BTreeSet<String> = body["parts"].as_object().expect("parts").keys().cloned().collect();
    assert_eq!(names, set_of(&PARTS), "{body:#}");
}

// Which part an edit changes

// behavior-alpha-14-planning: An edit of the approval policy changes the `helpers` part of a Check of `ApprovePayout` and no other
#[test]
fn an_edit_of_the_policy_changes_the_helpers_part_alone() {
    let repo = World::payouts().kept();
    assert_eq!(changed_after(&repo, APPROVES, POLICY), set_of(&["helpers"]));
}

// behavior-alpha-14-planning: An edit of the slice changes the `operation` part
#[test]
fn an_edit_of_the_slice_changes_the_operation_part() {
    let repo = World::payouts().kept();
    assert_eq!(changed_after(&repo, APPROVES, SLICE), set_of(&["operation"]));
}

// behavior-alpha-14-planning: An edit of a test file of the Check or of apparatus it reaches changes the `tests` part
#[test]
fn an_edit_of_a_test_file_changes_the_tests_part() {
    let repo = World::payouts().kept();
    assert_eq!(changed_after(&repo, APPROVES, "api/tests/ApproveTests.test"), set_of(&["tests"]));
}

// behavior-alpha-14-planning: An edit of a test file of the Check or of apparatus it reaches changes the `tests` part
#[test]
fn an_edit_of_reached_apparatus_changes_the_tests_part() {
    let mut world = World::payouts();
    let builder = world.area("api").unit("harness", "PayoutBuilder");
    world.check("api-tests", CREATES, "BuilderTests", Uses { units: &["PayoutBuilder"], ..Uses::default() });
    let repo = world.kept();
    assert_eq!(changed_after(&repo, CREATES, &builder), set_of(&["tests"]));
}

// behavior-alpha-14-planning: An edit of a unit of the role setup that the Check holds changes the `helpers` part
#[test]
fn an_edit_of_a_held_setup_changes_the_helpers_part() {
    let mut world = World::payouts();
    let api = world.area("api");
    api.unit("shared", "PayoutService");
    api.refer("ApprovePayout", "PayoutService");
    let setup = api.unit("setup", "PayoutsSetup");
    api.refer("PayoutsSetup", "PayoutService");
    let repo = world.kept();
    assert_eq!(changed_after(&repo, APPROVES, &setup), set_of(&["helpers"]));
}

// behavior-alpha-14-planning: An edit of global code, of what it uses, or of the schema changes the `global` part
#[test]
fn an_edit_of_global_code_changes_the_global_part() {
    let mut world = World::payouts();
    let middleware = world.area("api").unit("start-up", "AuthMiddleware");
    let repo = world.kept();
    assert_eq!(changed_after(&repo, APPROVES, &middleware), set_of(&["global"]));
}

// behavior-alpha-14-planning: An edit of global code, of what it uses, or of the schema changes the `global` part
#[test]
fn an_edit_of_what_global_code_uses_changes_the_global_part() {
    let mut world = World::payouts();
    let api = world.area("api");
    api.unit("start-up", "AuthMiddleware");
    let sessions = api.unit("shared", "SessionList");
    api.refer("AuthMiddleware", "SessionList");
    let repo = world.kept();
    assert_eq!(changed_after(&repo, APPROVES, &sessions), set_of(&["global"]));
}

// behavior-alpha-14-planning: An edit of global code, of what it uses, or of the schema changes the `global` part
#[test]
fn an_edit_of_the_schema_changes_the_global_part() {
    let mut world = World::payouts();
    let migration = world.area("api").unit("migration", "AddPayoutColumn");
    let repo = world.kept();
    assert_eq!(changed_after(&repo, APPROVES, &migration), set_of(&["global"]));
}

// behavior-alpha-14-planning: An edit of a file in no unit, or of a file the suite loads, changes the `other` part
#[test]
fn an_edit_of_a_file_in_no_unit_changes_the_other_part() {
    let mut world = World::payouts();
    world.area("api").written.insert("api/limits.json".to_string(), "{}\n".to_string());
    let repo = world.kept();
    assert_eq!(changed_after(&repo, APPROVES, "api/limits.json"), set_of(&["other"]));
}

/// Adds `loads` to one suite of the project file and commits it.
fn load(repo: &Repo, suite: &str, file: &str) {
    repo.replace(PROJECT_FILE, &format!("name = \"{suite}\"\narea"), &format!("name = \"{suite}\"\nloads = [\"{file}\"]\narea"));
    repo.commit_all("a suite loads a file");
}

// behavior-alpha-14-planning: An edit of a file in no unit, or of a file the suite loads, changes the `other` part
#[test]
fn an_edit_of_a_loaded_file_changes_the_other_part() {
    let mut world = World::payouts();
    world.area("api").written.insert("api/stand-ins/bank.json".to_string(), "{}\n".to_string());
    let repo = world.write();
    load(&repo, "api-tests", "api/stand-ins/bank.json");
    let repo = kept(repo);
    assert_eq!(changed_after(&repo, APPROVES, "api/stand-ins/bank.json"), set_of(&["other"]));
}

// behavior-alpha-14-planning: A file that holds units of two roles stands in the parts of both
#[test]
fn a_file_of_two_roles_stands_in_both_parts() {
    let mut world = World::payouts();
    let api = world.area("api");
    let file = "api/slices/Decisions.txt";
    api.unit_in_files("slice", "RejectPayout", &[(file, 1, 4)]);
    api.offer("RejectPayout", "POST /api/payouts/{id}/reject");
    api.unit_in_files("shared", "Decision", &[(file, 5, 9)]);
    api.refer("RejectPayout", "Decision");
    world.check("api-tests", REJECTS, "RejectTests", Uses { needs: &["api: POST /api/payouts/{id}/reject"], ..Uses::default() });
    let repo = world.kept();
    assert_eq!(changed_after(&repo, REJECTS, file), set_of(&["operation", "helpers"]));
}

// behavior-alpha-14-planning: An edit of a unit of a code role outside managed folders that the Check does not reach changes its `other` part
#[test]
fn an_unreached_unit_outside_managed_folders_changes_the_other_part() {
    let mut world = World::payouts();
    let file = "api/legacy/slices/GrantApproval.txt";
    world.area("api").unit_in_files("slice", "GrantApproval", &[(file, 1, 9)]);
    let repo = world.write();
    repo.replace(APPROVE_PROFILE, "managed = [\"api\"]", "managed = [\"api/slices\", \"api/policy\", \"api/tests\"]");
    repo.commit_all("the legacy folder is not managed");
    let repo = kept(repo);
    assert_eq!(changed_after(&repo, APPROVES, file), set_of(&["other"]));
}

// behavior-alpha-14-planning: An edit of an unreadable file changes the `other` part of the Checks that it owes
#[test]
fn an_edit_of_an_unreadable_file_changes_the_other_part() {
    let mut world = World::payouts();
    let file = "api/slices/Broken.txt";
    let api = world.area("api");
    api.written.insert(file.to_string(), "{\n".to_string());
    api.unreadable.push(json!({ "file": file, "reason": "line 1: unexpected end" }));
    let repo = world.kept();
    assert_eq!(changed_after(&repo, APPROVES, file), set_of(&["other"]));
}

/// The library area `domain`, whose global unit `PayoutClock` no code references, with a file in
/// no unit. The slice `RunSchedule` of `worker` calls `PayoutSchedule` of the library.
fn worker_with_a_library() -> (World, String) {
    let mut world = World::payouts();
    world.with_worker();
    let domain = world.area("domain");
    let schedule = domain.unit("shared", "PayoutSchedule");
    let clock = domain.unit("start-up", "PayoutClock");
    domain.written.insert("domain/holidays.json".to_string(), "[]\n".to_string());
    let worker = world.area("worker");
    worker.unit("slice", "RunSchedule");
    worker.refer_into("RunSchedule", &schedule);
    world.check("worker-tests", SCHEDULES, "ScheduleTests", Uses { units: &["RunSchedule"], ..Uses::default() });
    (world, clock)
}

// behavior-alpha-14-planning: The `global` part of a Check of a suite that starts `worker` holds the global units of a library area that `worker` reaches
#[test]
fn the_global_part_holds_the_global_units_of_a_reached_library() {
    let (world, clock) = worker_with_a_library();
    let repo = world.kept();
    assert_eq!(changed_after(&repo, SCHEDULES, &clock), set_of(&["global"]));
}

// behavior-alpha-14-planning: The `other` part of such a Check holds the files in no unit of that library area
#[test]
fn the_other_part_holds_the_files_in_no_unit_of_a_reached_library() {
    let (world, _) = worker_with_a_library();
    let repo = world.kept();
    assert_eq!(changed_after(&repo, SCHEDULES, "domain/holidays.json"), set_of(&["other"]));
}

// The files of an owed Check

// behavior-alpha-14-planning: `azimuth check show` of an owed Check names the changed part and the files of that part that differ
#[test]
fn check_show_names_the_files_under_their_part() {
    let repo = World::payouts().kept();
    repo.append(SLICE, "one more line\n");
    repo.append(POLICY, "one more line\n");
    let text = show_text(&repo, APPROVES);
    assert_eq!(
        (files_under(&text, "operation"), files_under(&text, "helpers")),
        (vec![SLICE.to_string()], vec![POLICY.to_string()]),
        "{text}"
    );
}

// behavior-alpha-14-planning: `files_changed` of a narrowed Check holds only files among the Check's inputs, so a changed file of another slice is not in it
#[test]
fn guard_files_changed_leaves_out_another_slice() {
    let repo = World::payouts().kept();
    repo.append(SLICE, "one more line\n");
    repo.append("api/slices/RefundPayout.txt", "one more line\n");
    assert_eq!(files_changed(&repo.check_show(APPROVES)), vec![SLICE.to_string()]);
}

// The method part

fn set_builder_version(repo: &Repo, area: &str, version: &str) {
    let name = format!("{area}.json");
    let text = std::fs::read_to_string(repo.beside(&name)).expect("the graph of the area");
    let mut document: Value = serde_json::from_str(&text).expect("a graph is JSON");
    document["builder"]["version"] = json!(version);
    repo.write_graph(&name, &document);
}

// behavior-alpha-14-planning: The method part of a narrowed Check changes when the builder's version changes, and the Check is owed
#[test]
fn a_new_builder_version_changes_the_method_part() {
    let repo = World::payouts().kept();
    set_builder_version(&repo, "api", "2");
    let check = repo.check_show(APPROVES);
    assert_eq!((check["state"].as_str(), parts_changed_set(&check)), (Some("owed"), set_of(&["method"])), "{check:#}");
}

// behavior-alpha-14-planning: Raising the version of a graph builder changes the method part of every Check that a builder reads
#[test]
fn a_new_builder_version_owes_every_check_that_a_builder_reads() {
    let mut world = World::payouts();
    world.with_worker();
    let repo = world.kept();
    set_builder_version(&repo, "api", "2");
    assert_eq!(owed(&repo), checks(&EVERY_PAYOUTS_CHECK));
}

// behavior-alpha-14-planning: An edit of the structure profile changes the method part and owes every Check that the profile's builder narrows
#[test]
fn an_edit_of_the_structure_profile_changes_the_method_part() {
    let repo = World::payouts().kept();
    repo.append(APPROVE_PROFILE, "\n# payouts\n");
    assert_eq!(parts_changed_set(&repo.check_show(APPROVES)), set_of(&["method"]));
}

// behavior-alpha-14-planning: An edit of the structure profile changes the method part and owes every Check that the profile's builder narrows
#[test]
fn an_edit_of_the_structure_profile_owes_every_check_the_builder_narrows() {
    let repo = World::payouts().kept();
    repo.append(APPROVE_PROFILE, "\n# payouts\n");
    assert_eq!(owed(&repo), checks(&API_CHECKS));
}

/// The payouts world whose profile of `api` includes a concern file.
fn payouts_with_a_concern() -> Repo {
    let repo = World::payouts().write();
    repo.write(CONCERN, "# the concern of payouts\n");
    let profile = repo.read(APPROVE_PROFILE);
    repo.write(APPROVE_PROFILE, &format!("include = [\"{CONCERN}\"]\n{profile}"));
    repo.commit_all("a concern file");
    kept(repo)
}

// behavior-alpha-14-planning: An edit of a concern file of the structure profile does so too
#[test]
fn an_edit_of_a_concern_file_changes_the_method_part() {
    let repo = payouts_with_a_concern();
    repo.append(CONCERN, "# one more line\n");
    assert_eq!(parts_changed_set(&repo.check_show(APPROVES)), set_of(&["method"]));
}

// behavior-alpha-14-planning: An edit of a concern file of the structure profile does so too
#[test]
fn an_edit_of_a_concern_file_owes_every_check_the_builder_narrows() {
    let repo = payouts_with_a_concern();
    repo.append(CONCERN, "# one more line\n");
    assert_eq!(owed(&repo), checks(&API_CHECKS));
}

// behavior-alpha-14-planning: The `method` of a stored result names the graph builder and its version
#[test]
fn the_method_names_the_graph_builder_and_its_version() {
    let repo = World::payouts().kept();
    let method = body_of(&repo, APPROVES)["method"].clone();
    assert_eq!(method["providers"], json!([{ "name": "test-graph-builder", "version": "1" }]), "{method:#}");
}

// behavior-alpha-14-planning: `method` of a stored result of a narrowed Check holds `providers` and `profiles`
#[test]
fn the_method_holds_providers_and_the_profile_files() {
    let repo = payouts_with_a_concern();
    let method = body_of(&repo, APPROVES)["method"].clone();
    let id = |file: &str| format!("file-1:{}", repo.git(&["hash-object", file]).trim());
    assert_eq!(method["profiles"], json!([{ "area": "api", "files": [id(APPROVE_PROFILE), id(CONCERN)] }]), "{method:#}");
    assert!(method["providers"].as_array().is_some_and(|providers| !providers.is_empty()), "{method:#}");
}

// The change of scheme

// behavior-alpha-14-planning: A result stored under `parts-1` leaves its Check owed with the detail "method changed: `parts-1` became `parts-2`"
#[test]
fn a_result_under_parts_1_is_owed_with_the_changed_scheme() {
    let repo = payouts_under_parts_1();
    let check = repo.check_show(APPROVES);
    assert_eq!(check["detail"], CHANGED_SCHEME, "{check:#}");
}

// behavior-alpha-14-planning: Every Check with such a result is owed once, also one whose files did not change
#[test]
fn every_check_with_a_result_under_parts_1_is_owed_for_the_scheme() {
    let repo = payouts_under_parts_1();
    assert_eq!(owed_for_the_scheme(&repo), checks(&EVERY_PAYOUTS_CHECK));
}

// behavior-alpha-14-planning: One `azimuth run` after the change of scheme keeps those Checks
#[test]
fn one_run_after_the_change_of_scheme_keeps_the_checks() {
    let repo = payouts_under_parts_1();
    assert_eq!(owed_for_the_scheme(&repo), checks(&EVERY_PAYOUTS_CHECK), "the Checks to settle");
    repo.run_json(&[], 0);
    assert_eq!(owed(&repo), checks(&[]));
}

// The schemes of a result

/// The result of one Check of the sample, whose area has no structure profile, on an edited tree.
fn sample_result_on_edits() -> Value {
    let repo = Repo::sample();
    repo.append(PRODUCT_FILE, "renewals do not count\n");
    repo.run_json(&[], 0);
    repo.result_of(SIXTH_LOAN)["body"].clone()
}

// behavior-alpha-14-planning: The claim digests stay `text-1` and the file digests `file-1`
#[test]
fn guard_claim_digests_stay_text_1_and_file_digests_file_1() {
    let body = sample_result_on_edits();
    assert!(part_of(&body, "claim").starts_with("text-1:"), "{body:#}");
    assert!(body["tree"]["edits"][0]["id"].as_str().is_some_and(|id| id.starts_with("file-1:")), "{body:#}");
}

// behavior-alpha-14-planning: The digest of model text names `text-1`, of a file `file-1`, and a fingerprint `parts-2`
#[test]
fn model_text_a_file_and_a_fingerprint_name_their_schemes() {
    let body = sample_result_on_edits();
    for (digest, scheme) in [
        (&body["parts"]["claim"], "text-1:"),
        (&body["tree"]["edits"][0]["id"], "file-1:"),
        (&body["fingerprint"], "parts-2:"),
    ] {
        assert!(digest.as_str().is_some_and(|text| text.starts_with(scheme) && is_digest(text)), "{digest} is not {scheme}: {body:#}");
    }
}

// behavior-alpha-14-planning: `method.schemes` holds `file-1`, `parts-2` and `text-1`, sorted by name, and not `record-1`
#[test]
fn the_schemes_of_the_method_are_file_1_parts_2_and_text_1() {
    let body = sample_result_on_edits();
    assert_eq!(body["method"]["schemes"], json!(["file-1", "parts-2", "text-1"]), "{body:#}");
}

// Suites that no builder reads

// behavior-alpha-14-planning: A suite that no graph builder reads is owed by an edit of any file in its repository, also a file of an area it does not start
#[test]
fn guard_an_unread_suite_is_owed_by_an_edit_of_an_area_it_does_not_start() {
    let mut world = World::payouts();
    world.with_website();
    world.with_unread_suite();
    let layout = world.area("website").unit("start-up", "Layout");
    let repo = world.kept();
    repo.append(&layout, "one more line\n");
    assert!(owed(&repo).contains(CLI_LISTS));
}

// behavior-alpha-14-planning: Such a Check is owed with the reason "no builder reads this suite"
#[test]
fn an_unread_suite_is_owed_because_no_builder_reads_it() {
    let mut world = World::payouts();
    world.with_unread_suite();
    let repo = world.kept();
    repo.append(SLICE, "one more line\n");
    let text = show_text(&repo, CLI_LISTS);
    assert!(text.contains(NO_BUILDER), "{text}");
}

// behavior-alpha-14-planning: A project with no structure profile keeps the reason for every suite and every edit
#[test]
fn a_project_with_no_profile_gives_the_reason_for_every_suite_and_edit() {
    for file in ["desk/returns.txt", "README.md", "dotnet/LibraryDesk/Desk.cs"] {
        let repo = Repo::sample();
        repo.run_json(&[], 0);
        repo.append(file, "\none more line\n");
        for check in ALL_CHECKS {
            let text = show_text(&repo, check);
            assert!(text.contains(NO_BUILDER), "{check} after an edit of {file}:\n{text}");
        }
    }
}

// Runs

// behavior-alpha-14-planning: A second run on an unchanged tree keeps every narrowed Check
#[test]
fn guard_a_second_run_on_an_unchanged_tree_keeps_every_check() {
    let repo = World::payouts().kept();
    repo.clear_log();
    repo.run_json(&[], 0);
    assert!(repo.adapter_runs().is_empty(), "the adapter ran although every Check is kept");
}

// behavior-alpha-14-planning: `azimuth run` computes each Check's fingerprint before it starts an adapter
#[test]
fn guard_the_fingerprint_is_computed_before_the_adapter_starts() {
    let repo = World::payouts().write();
    let slice = repo.path(SLICE).display().to_string();
    repo.replace(PROJECT_FILE, "needs = []", "needs = [\"payout-scanner\"]");
    repo.append(PROJECT_FILE, &format!("\n[[facility]]\nname = \"payout-scanner\"\nproof = \"facility-probe edit {slice}\"\n"));
    repo.commit_all("the suite needs a facility");
    repo.run_json(&[], 1);
    assert!(repo.results_of(APPROVES).is_empty(), "a result stands for the edited slice");
}

// The file that pins an adapter

/// Puts a program of this name before every other on the PATH, which starts the text-suite adapter
/// whatever its arguments are. The command line of a suite can then name the adapter of a stack.
fn stand_for(repo: &mut Repo, program: &str) {
    use std::os::unix::fs::PermissionsExt;
    let shims = repo.beside("shims");
    std::fs::create_dir_all(&shims).expect("the folder of the program");
    let path = shims.join(program);
    let adapter = binaries_dir().join("text-suite-adapter");
    std::fs::write(&path, format!("#!/bin/sh\nexec \"{}\"\n", adapter.display())).expect("the program is written");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("the program is executable");
    let mut folders = vec![shims, binaries_dir()];
    folders.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    let joined = std::env::join_paths(folders).expect("a PATH");
    repo.set_env("PATH", joined.to_str().expect("a PATH of UTF-8"));
}

/// Writes the command line of the adapter of one suite.
fn use_adapter(repo: &Repo, suite: &str, command: &str) {
    let project = repo.read(PROJECT_FILE);
    let (before, table) = project.split_once(&format!("name = \"{suite}\"")).expect("the suite");
    let table = table.replacen("adapter = \"text-suite-adapter\"", &format!("adapter = \"{command}\""), 1);
    repo.write(PROJECT_FILE, &format!("{before}name = \"{suite}\"{table}"));
}

// The pin file is also loaded by `worker-tests`, so no other rule makes it an input of the suite.

// behavior-alpha-14-planning: An edit of `.config/dotnet-tools.json`, which pins the adapter, owes every Check of the suite
#[test]
fn an_edit_of_the_tool_manifest_owes_every_check_of_the_suite() {
    let pin = ".config/dotnet-tools.json";
    let mut world = World::payouts();
    world.with_worker();
    let mut repo = world.write();
    repo.write(pin, "{ \"tools\": { \"azimuth-xunit\": { \"version\": \"0.2.0\" } } }\n");
    use_adapter(&repo, "api-tests", "dotnet azimuth-xunit");
    load(&repo, "worker-tests", pin);
    stand_for(&mut repo, "dotnet");
    let repo = kept(repo);
    repo.replace(pin, "0.2.0", "0.3.0");
    assert_eq!(owed(&repo), checks(&["a-api-answers", APPROVES, REFUNDS, WORKER_GUARD]));
}

// behavior-alpha-14-planning: Raising the pin of the Playwright adapter in its `package.json` owes every Check of the suite
#[test]
fn raising_the_playwright_pin_owes_every_check_of_the_suite() {
    let pin = "website/package.json";
    let mut world = World::payouts();
    world.with_worker();
    world.with_website();
    world.check("website-tests", OPENS, "PageTests", Uses::default());
    let mut repo = world.write();
    repo.write(pin, "{ \"devDependencies\": { \"@azimuth-sh/playwright\": \"0.2.0\" } }\n");
    use_adapter(&repo, "website-tests", "npx --no @azimuth-sh/playwright");
    load(&repo, "worker-tests", pin);
    stand_for(&mut repo, "npx");
    let repo = kept(repo);
    repo.replace(pin, "0.2.0", "0.3.0");
    assert_eq!(owed(&repo), checks(&[WEBSITE_GUARD, OPENS, WORKER_GUARD]));
}

// behavior-alpha-14-planning: An edit of the project file owes every Check of a suite whose adapter is the adapter for `cargo test` or the command adapter
#[test]
fn an_edit_of_the_project_file_owes_every_check_of_a_command_adapter_suite() {
    use std::os::unix::fs::PermissionsExt;
    let mut world = World::payouts();
    world.with_worker();
    world.area("worker").unit("slice", "RunSchedule");
    world.check("worker-tests", SCHEDULES, "ScheduleTests", Uses { units: &["RunSchedule"], ..Uses::default() });
    let repo = world.write();
    use_adapter(&repo, "worker-tests", "azimuth command-adapter");
    for (check, unit) in [(WORKER_GUARD, "WorkerAnswers"), (SCHEDULES, "ScheduleTests")] {
        let file = format!("worker/tests/{unit}.test");
        repo.write(&file, &format!("#!/bin/sh\n# Check: {check}\nexit 0\n"));
        std::fs::set_permissions(repo.path(&file), std::fs::Permissions::from_mode(0o755)).expect("the file is executable");
    }
    repo.commit_all("the worker suite runs through the command adapter");
    let repo = kept(repo);
    repo.append(PROJECT_FILE, "\n# payouts\n");
    assert_eq!(owed(&repo), checks(&[WORKER_GUARD, SCHEDULES]));
}

// The project file

/// The payouts world with `api` and `worker`, after a run, where the entry of `worker-tests` then
/// gets a time limit. The limit is read by nothing that a fingerprint holds but the entry itself.
fn payouts_with_an_edited_suite_entry() -> Repo {
    let mut world = World::payouts();
    world.with_worker();
    world.area("worker").unit("slice", "RunSchedule");
    world.check("worker-tests", SCHEDULES, "ScheduleTests", Uses { units: &["RunSchedule"], ..Uses::default() });
    let repo = world.kept();
    repo.replace(PROJECT_FILE, "name = \"worker-tests\"\n", "name = \"worker-tests\"\ntime_limit_minutes = 30\n");
    repo
}

// behavior-alpha-14-planning: An edit of a suite's own entry in the project file owes every Check of that suite, and owes no Check of another suite
#[test]
fn an_edit_of_a_suite_entry_owes_every_check_of_that_suite_alone() {
    let repo = payouts_with_an_edited_suite_entry();
    assert_eq!(owed(&repo), checks(&[WORKER_GUARD, SCHEDULES]));
}

// behavior-alpha-14-planning: An edit of a suite's own entry in the project file owes every Check of that suite, and owes no Check of another suite
#[test]
fn an_edit_of_a_suite_entry_changes_the_other_part() {
    let repo = payouts_with_an_edited_suite_entry();
    assert_eq!(parts_changed_set(&repo.check_show(SCHEDULES)), set_of(&["other"]));
}

// With no area `model`, the area `api` is the only one that holds the project file.

// behavior-alpha-14-planning: An edit of the project file that changes no suite's entry owes no narrowed Check of a suite whose adapter it does not pin, also where an area of code mounts the project file
#[test]
fn an_edit_of_the_project_file_outside_the_suite_entries_owes_no_check() {
    let mut world = World::payouts();
    world.with_worker();
    let repo = world.write();
    repo.replace(PROJECT_FILE, "\n[[area]]\nname = \"model\"\nrepository = \"payouts\"\n", "");
    repo.replace(REPOSITORY_FILE, "\n[[area]]\nname = \"model\"\nmounts = [\"azimuth\"]\n", "");
    repo.replace(REPOSITORY_FILE, "mounts = [\"api\"]", "mounts = [\"api\", \"azimuth\"]");
    repo.commit_all("the area of api mounts the model");
    let repo = kept(repo);
    repo.append(PROJECT_FILE, "\n[[facility]]\nname = \"payout-scanner\"\nproof = \"facility-probe payout-scanner\"\n");
    assert_eq!(owed(&repo), checks(&[]));
}
