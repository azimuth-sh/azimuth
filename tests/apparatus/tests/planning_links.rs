//! Step 28 of docs/increments/alpha-14-planning.md: links in planning and guarded finders. The
//! builder is `test-graph-builder`, which prints the document a test wrote. A need names under
//! `finder` the `[[need]]` entry that picked out its call.
//!
//! Each test runs the Checks once, so that all are kept, edits a file, and reads from
//! `azimuth status` which Checks are owed. Every suite has a guard Check, `a-<component>-answers`,
//! whose one test uses nothing and whose id sorts first. It is the floor Check of its suite, so the
//! guards are left out of what a test compares. The slice `CancelPayout` is reached by no test, so
//! an edit of it owes a Check only where planning widens to every unit of `api`.

use std::collections::{BTreeMap, BTreeSet};

use azimuth_tests::*;
use serde_json::Value;

const APPROVES: &str = "approves-a-pending-payout";
const REFUNDS: &str = "refunds-a-paid-payout";
const CREATES: &str = "creates-a-payout";
const SCHEDULES: &str = "schedules-a-payout";
const SHOWS: &str = "shows-the-page-of-a-payout";

const API_GUARD: &str = "a-api-answers";
const WORKER_GUARD: &str = "a-worker-answers";
const WEBSITE_GUARD: &str = "a-website-answers";

const APPROVE_ROUTE: &str = "POST /api/payouts/{id}/approve";
const REFUND_ROUTE: &str = "POST /api/payouts/{id}/refund";
const CANCEL_ROUTE: &str = "POST /api/payouts/{id}/cancel";
const CREATE_ROUTE: &str = "POST /api/payouts";
const GET_ROUTE: &str = "GET /api/payouts/{id}";
const PAGE_ROUTE: &str = "GET /payouts/{id}";

const APPROVE_NEED: &str = "api: POST /api/payouts/{id}/approve";
const REFUND_NEED: &str = "api: POST /api/payouts/{id}/refund";
const CREATE_NEED: &str = "api: POST /api/payouts";
const GET_NEED: &str = "api: GET /api/payouts/{id}";
const PAGE_NEED: &str = "website: GET /payouts/{id}";
const SCHEDULE_NEED: &str = "api: GET /api/payouts/schedule";

const CANCEL_FILE: &str = "api/slices/CancelPayout.txt";
const REFUND_FILE: &str = "api/slices/RefundPayout.txt";

/// The finder of the tests of `api`.
const CALLS: &str = "tests-call-api";
const OTHER_CALLS: &str = "tests-call-api-by-client";
/// The rule that a helper which opens a `Socket` breaks.
const NO_SOCKET: &str = "tests-use-no-lower-level-http";
const NO_UDP: &str = "tests-use-no-udp";
// A rule id is unique in a repository, so the guard of each other area has its own.
const WEBSITE_NO_SOCKET: &str = "website-tests-use-no-lower-level-http";
const DOMAIN_NO_SOCKET: &str = "domain-tests-use-no-lower-level-http";

const HTTP_FACT: &str = "\n[[fact]]\nname = \"low_level_http\"\nselect = [{ creation = { type = [\"System.Net.Sockets.Socket\"] } }]\ncolumns = { api = \"callee\" }\n";

fn need_entry(name: &str, component: &str, further: &str, guarded_by: &[&str]) -> String {
    let guards = if guarded_by.is_empty() {
        String::new()
    } else {
        let ids: Vec<String> = guarded_by.iter().map(|id| format!("\"{id}\"")).collect();
        format!("guarded_by = [{}]\n", ids.join(", "))
    };
    format!("\n[[need]]\nname = \"{name}\"\nreceiver = \"System.Net.Http.HttpClient\"\ncomponent = \"{component}\"\n{further}{guards}")
}

fn enforced_rule(id: &str, verdict: &str) -> String {
    format!("\n[[rule]]\nid = \"{id}\"\nsays = \"A test reaches api through HttpClient.\"\n{verdict}\n")
}

/// No unit of a test or of apparatus opens a `Socket`.
fn socket_rule(id: &str) -> String {
    enforced_rule(id, "forbidden = { fact = \"low_level_http\", in_roles = [\"test\", \"apparatus\"] }")
}

fn udp_rule() -> String {
    enforced_rule(NO_UDP, "forbidden = { fact = \"low_level_http\", where = [{ api = \"UdpClient\" }] }")
}

/// The finder `tests-call-api` with these guards, and the rules of the profile.
fn guarded(guards: &[&str], rules: &str) -> String {
    format!("{HTTP_FACT}{}{rules}", need_entry(CALLS, "api", "", guards))
}

/// Each kind with its folder, its role and its further lines.
const KINDS: [(&str, &str, &str, &str); 5] = [
    ("slice", "slices", "operation", ""),
    ("shared", "shared", "shared", ""),
    ("harness", "harness", "apparatus", ""),
    ("test", "tests", "test", ""),
    ("policy", "policy", "private", ""),
];

fn kind_named(kind: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    KINDS
        .into_iter()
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
    needs: Vec<Value>,
    offers: Vec<Value>,
    tests: Vec<Value>,
    /// The rows of the declared fact `low_level_http`.
    sockets: Vec<Value>,
    /// The file of each unit, by its name.
    files: BTreeMap<String, String>,
    written: BTreeMap<String, String>,
    profiled: bool,
    /// Keys of the top level of the profile.
    top: String,
    /// The managed folders, or the whole area.
    managed: Option<Vec<String>>,
    /// The `[[need]]`, `[[fact]]` and `[[rule]]` tables of the profile.
    tables: String,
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

    fn refer_into(&mut self, from: &str, to_file: &str) {
        let file = self.file(from);
        self.references.push(json!({ "from": from, "to_file": to_file, "to_line": 6, "member": "Run", "file": file, "line": 7 }));
    }

    /// A need that the `[[need]]` entry of this name picked out.
    fn need(&mut self, unit: &str, finder: &str, kind: &str, address: &str) {
        let file = self.file(unit);
        self.needs.push(json!({ "unit": unit, "kind": kind, "address": address, "finder": finder, "file": file, "line": 6 }));
    }

    /// A call of `Socket` by the unit, one row of `low_level_http`.
    fn socket(&mut self, unit: &str) {
        let file = self.file(unit);
        self.sockets.push(json!({ "unit": unit, "file": file, "line": 5, "columns": { "api": "Socket" } }));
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
            "needs": self.needs,
            "offers": self.offers,
            "tests": self.tests,
            "facts": { "low_level_http": self.sockets },
        }))
    }
}

// The repository

/// What one test uses: needs as addresses with the component, units of its area, and files of
/// other areas.
#[derive(Default, Clone, Copy)]
struct Uses<'a> {
    needs: &'a [&'a str],
    /// The `[[need]]` entry that picked out those calls.
    finder: &'a str,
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
                code.need(unit, uses.finder, "route", address);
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
            let kinds: String = KINDS
                .into_iter()
                .map(|(kind, folder, role, lines)| {
                    let extension = if kind == "test" { "test" } else { "txt" };
                    format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"**/{folder}/{{Name}}.{extension}\" }}\nunit_name = \"{{Name}}\"\n{lines}")
                })
                .collect();
            let builder = graph_builder_table(&format!("--document {}", graph.display()));
            let managed = code.managed.clone().unwrap_or_else(|| vec![area.clone()]);
            let managed: Vec<String> = managed.iter().map(|folder| format!("\"{folder}\"")).collect();
            let profile = format!("managed = [{}]\n{}\n{builder}{kinds}{}", managed.join(", "), code.top, code.tables);
            repo.write(&format!("azimuth/structure/{area}.toml"), &profile);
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

// The payouts worlds

/// The component `api` with the slices `ApprovePayout`, `RefundPayout` and `CancelPayout`, a
/// finder of its tests with these guards, and Checks of the first two slices.
fn payouts(tables: String) -> World {
    let mut world = World::default();
    world.component("api", &["api"]);
    let api = world.area("api");
    api.tables = tables;
    api.slice("ApprovePayout", APPROVE_ROUTE);
    api.slice("RefundPayout", REFUND_ROUTE);
    api.slice("CancelPayout", CANCEL_ROUTE);
    world.suite("api-tests", "api", "tests", &["api"]);
    world.check("api-tests", API_GUARD, "ApiAnswers", Uses::default());
    world.check("api-tests", APPROVES, "ApproveTests", Uses { needs: &[APPROVE_NEED], finder: CALLS, ..Uses::default() });
    world.check("api-tests", REFUNDS, "RefundTests", Uses { needs: &[REFUND_NEED], finder: CALLS, ..Uses::default() });
    world
}

fn guarded_payouts() -> World {
    payouts(guarded(&[NO_SOCKET], &socket_rule(NO_SOCKET)))
}

/// The helper `PayoutSocket`, which opens a `Socket`, at a path under the harness folder.
fn open_a_socket(world: &mut World) -> String {
    let api = world.area("api");
    let helper = api.unit("harness", "PayoutSocket");
    api.socket("PayoutSocket");
    helper
}

/// A browser suite of `website`, whose test opens the page of one payout, and the page calls
/// `GetPayout` of `api`. `ListPayouts` shares no address with the page.
fn page_world() -> World {
    let mut world = World::default();
    world.component("api", &["api"]);
    world.component("website", &["website"]);
    let api = world.area("api");
    api.tables = HTTP_FACT.to_string() + &socket_rule(NO_SOCKET);
    api.slice("GetPayout", GET_ROUTE);
    api.slice("ListPayouts", CREATE_ROUTE);
    let website = world.area("website");
    website.tables = format!(
        "{HTTP_FACT}{}{}{}",
        need_entry("website-calls-api", "api", "", &[WEBSITE_NO_SOCKET]),
        need_entry("tests-open-pages", "website", "", &[WEBSITE_NO_SOCKET]),
        socket_rule(WEBSITE_NO_SOCKET)
    );
    website.unit("slice", "PayoutPage");
    website.offer("PayoutPage", PAGE_ROUTE);
    website.need("PayoutPage", "website-calls-api", "route", GET_NEED);
    world.suite("website-e2e", "website", "tests", &["website", "api"]);
    world.check("website-e2e", WEBSITE_GUARD, "WebsiteAnswers", Uses::default());
    world.check("website-e2e", SHOWS, "PageTests", Uses { needs: &[PAGE_NEED], finder: "tests-open-pages", ..Uses::default() });
    world
}

/// A gRPC method of `api`, a published link kind, which a test of `api` calls.
fn grpc_world() -> World {
    const METHOD: &str = "payouts.v1.Payouts/Approve";
    let mut world = guarded_payouts();
    let api = world.area("api");
    api.top = "link_kinds = [\"grpc\"]\n".to_string();
    api.tables.push_str(&need_entry("tests-call-grpc", "api", "kind = \"grpc\"\n", &[NO_SOCKET]));
    api.unit("slice", "ScheduleGrpc");
    let file = api.file("ScheduleGrpc");
    api.offers.push(json!({ "unit": "ScheduleGrpc", "kind": "grpc", "address": METHOD, "file": file, "line": 4 }));
    world.check("api-tests", SCHEDULES, "ScheduleTests", Uses::default());
    let api = world.area("api");
    let needed = format!("api: {METHOD}");
    api.need("ScheduleTests", "tests-call-grpc", "grpc", &needed);
    for test in &mut api.tests {
        if test["unit"] == "ScheduleTests" {
            test["needs"] = json!([needed]);
        }
    }
    world
}

/// The component `worker`, whose slice calls `PayoutNotifier` of the library `domain`, which calls
/// the refund route of `api`.
fn library_need_world() -> World {
    let mut world = guarded_payouts();
    world.component("worker", &["worker"]);
    let domain = world.area("domain");
    domain.tables = format!("{HTTP_FACT}{}{}", need_entry("domain-calls-api", "api", "", &[DOMAIN_NO_SOCKET]), socket_rule(DOMAIN_NO_SOCKET));
    let notifier = domain.unit("shared", "PayoutNotifier");
    domain.need("PayoutNotifier", "domain-calls-api", "route", REFUND_NEED);
    let worker = world.area("worker");
    worker.unit("slice", "RunSchedule");
    worker.refer_into("RunSchedule", &notifier);
    world.suite("worker-tests", "worker", "tests", &["worker", "api"]);
    world.check("worker-tests", WORKER_GUARD, "WorkerAnswers", Uses::default());
    world.check("worker-tests", SCHEDULES, "ScheduleTests", Uses { units: &["RunSchedule"], ..Uses::default() });
    world
}

/// A test of `api` calls a route that only the library `domain` offers.
fn library_offer_world() -> World {
    let mut world = guarded_payouts();
    let domain = world.area("domain");
    domain.unit("shared", "ScheduleHandler");
    domain.offer("ScheduleHandler", "GET /api/payouts/schedule");
    world.check("api-tests", SCHEDULES, "ScheduleTests", Uses { needs: &[SCHEDULE_NEED], finder: CALLS, ..Uses::default() });
    world
}

// Links

// behavior-alpha-14-planning: Planning follows a link from a page that a browser test opens to the unit that offers the route the page calls, so an edit of `Payouts/GetPayout` owes the Check
#[test]
fn the_slice_behind_a_page_that_a_browser_test_opens_owes_the_check() {
    let repo = page_world().kept();
    assert_eq!(narrowed_after(&repo, "api/slices/GetPayout.txt"), checks(&[SHOWS]));
}

// behavior-alpha-14-planning: A link does not join two units that share no address
#[test]
fn a_slice_that_shares_no_address_with_the_page_owes_nothing() {
    let repo = page_world().kept();
    assert_eq!(narrowed_after(&repo, "api/slices/ListPayouts.txt"), checks(&[]));
}

// behavior-alpha-14-planning: A link of a published kind from `link_kinds` is followed as a route is
#[test]
fn the_offer_of_a_published_kind_owes_the_check() {
    let repo = grpc_world().kept();
    assert_eq!(narrowed_after(&repo, "api/slices/ScheduleGrpc.txt"), checks(&[SCHEDULES]));
}

// behavior-alpha-14-planning: A link of a published kind from `link_kinds` is followed as a route is
#[test]
fn a_check_that_needs_a_published_kind_stays_narrowed() {
    let repo = grpc_world().kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[]));
}

// Guarded finders

// behavior-alpha-14-planning: A finder narrows while every rule in its `guarded_by` is enforced and passes on the current code
#[test]
fn a_finder_with_enforced_passing_guards_narrows() {
    let repo = payouts(guarded(&[NO_SOCKET, NO_UDP], &(socket_rule(NO_SOCKET) + &udp_rule()))).kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[]));
}

// behavior-alpha-14-planning: While a rule in `guarded_by` has `level = "review"`, every unit of the far component counts for every Check whose tests use the finder
#[test]
fn a_finder_guarded_by_a_review_rule_does_not_narrow() {
    let rule = enforced_rule(
        NO_SOCKET,
        "level = \"review\"\nauthor_guide = \"Call api through HttpClient.\"\nreviewer_guide = \"Does a test open a socket?\"",
    );
    let repo = payouts(guarded(&[NO_SOCKET], &rule)).kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[APPROVES, REFUNDS]));
}

// behavior-alpha-14-planning: While such a rule has `level = "warn"`, every unit of the far component counts for those Checks
#[test]
fn a_finder_guarded_by_a_warning_rule_does_not_narrow() {
    let rule = enforced_rule(
        NO_SOCKET,
        "level = \"warn\"\nforbidden = { fact = \"low_level_http\", in_roles = [\"test\", \"apparatus\"] }",
    );
    let repo = payouts(guarded(&[NO_SOCKET], &rule)).kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[APPROVES, REFUNDS]));
}

// behavior-alpha-14-planning: While such a rule is broken on the current code, such as by a test helper that opens a `Socket`, every unit of `api` counts for those Checks
#[test]
fn a_helper_that_opens_a_socket_widens_the_checks_of_the_finder() {
    let mut world = guarded_payouts();
    open_a_socket(&mut world);
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[APPROVES, REFUNDS]));
}

// behavior-alpha-14-planning: Once the code is fixed, those Checks narrow again
#[test]
fn a_fixed_helper_narrows_the_checks_again() {
    let mut world = guarded_payouts();
    let helper = open_a_socket(&mut world);
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[APPROVES, REFUNDS]), "the broken guard widens first");

    let api = world.area("api");
    api.sockets.clear();
    repo.write(&helper, "the helper calls HttpClient\n");
    repo.write_graph("api.json", &api.document());
    repo.azimuth(&["run", "--json"]);
    assert!(owed(&repo).is_empty(), "not every Check is kept after the second run");

    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[]));
}

// behavior-alpha-14-planning: A finder that names two guards, one of them broken, does not narrow
#[test]
fn a_finder_with_one_broken_guard_of_two_does_not_narrow() {
    let mut world = payouts(guarded(&[NO_UDP, NO_SOCKET], &(udp_rule() + &socket_rule(NO_SOCKET))));
    open_a_socket(&mut world);
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[APPROVES, REFUNDS]));
}

// behavior-alpha-14-planning: A Check whose tests use no unguarded finder stays narrowed while another finder is unguarded
#[test]
fn a_check_of_another_finder_stays_narrowed() {
    let mut world = payouts(guarded(&[NO_SOCKET], &(socket_rule(NO_SOCKET) + &udp_rule())));
    open_a_socket(&mut world);
    let api = world.area("api");
    api.tables.push_str(&need_entry(OTHER_CALLS, "api", "", &[NO_UDP]));
    api.slice("CreatePayout", CREATE_ROUTE);
    world.check("api-tests", CREATES, "CreateTests", Uses { needs: &[CREATE_NEED], finder: OTHER_CALLS, ..Uses::default() });
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[APPROVES, REFUNDS]));
}

// behavior-alpha-14-planning: A finder reached through a test helper counts as used by the test
#[test]
fn a_finder_in_a_test_helper_is_used_by_the_test() {
    let mut world = payouts(HTTP_FACT.to_string() + &need_entry(CALLS, "api", "", &[]) + &need_entry(OTHER_CALLS, "api", "", &[NO_SOCKET]) + &socket_rule(NO_SOCKET));
    let api = world.area("api");
    // The tests of `APPROVES` and `REFUNDS` call through the guarded finder.
    for need in &mut api.needs {
        need["finder"] = json!(OTHER_CALLS);
    }
    api.slice("CreatePayout", CREATE_ROUTE);
    api.unit("harness", "PayoutBuilder");
    api.need("PayoutBuilder", CALLS, "route", CREATE_NEED);
    world.check("api-tests", CREATES, "BuilderTests", Uses { units: &["PayoutBuilder"], ..Uses::default() });
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[CREATES]));
}

// behavior-alpha-14-planning: A finder with no `guarded_by` never narrows
#[test]
fn a_finder_with_no_guard_never_narrows() {
    let repo = payouts(guarded(&[], &socket_rule(NO_SOCKET))).kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[APPROVES, REFUNDS]));
}

// behavior-alpha-14-planning: A call that no offer finder reads leaves the need with no offer and its Check unnarrowed, with no guard declared
#[test]
fn a_need_whose_offer_no_finder_read_leaves_the_check_unnarrowed() {
    let mut world = guarded_payouts();
    // The builder reads no offer for the refund route, and the offer side has no guard.
    world.area("api").offers.retain(|offer| offer["unit"] != "RefundPayout");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[REFUNDS]));
}

// behavior-alpha-14-planning: `azimuth structure lint` still gives a `link` row for a need of a finder that does not narrow
#[test]
fn lint_still_matches_the_link_of_an_unguarded_finder() {
    let mut world = payouts(need_entry(CALLS, "api", "", &[]));
    let api = world.area("api");
    api.tables.push_str("\n[[rule]]\nid = \"no-link\"\nlevel = \"warn\"\nsays = \"No such link.\"\nforbidden = { fact = \"link\" }\n");
    let repo = world.write();
    let output = repo.azimuth(&["structure", "lint", "--json"]);
    let document = output.json();
    let mut files: Vec<String> = document["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("no findings list: {}", output.text()))
        .iter()
        .filter(|finding| finding["rule"] == "no-link")
        .map(|finding| finding["file"].as_str().unwrap_or_default().to_string())
        .collect();
    files.sort();
    assert_eq!(files, ["api/tests/ApproveTests.test", "api/tests/RefundTests.test"], "{document:#}");
}

// behavior-alpha-14-planning: A `guarded_by` that names no rule of the structure profile is a reading error
#[test]
fn a_guard_that_names_no_rule_is_a_reading_error() {
    let profile = "azimuth/structure/api.toml";
    let repo = payouts(guarded(&["tests-use-no-lower-level-htp"], &socket_rule(NO_SOCKET))).write();
    let line = repo.line_of(profile, "guarded_by");
    repo.expect_reading_error(Some(profile), Some(line));
}

// behavior-alpha-14-planning: A finder whose guarding rule is broken outside the managed folders does not narrow
#[test]
fn a_guard_broken_outside_the_managed_folders_does_not_narrow() {
    let mut world = guarded_payouts();
    let api = world.area("api");
    api.managed = Some(vec!["api/slices".to_string(), "api/tests".to_string()]);
    api.unit_in_files("harness", "OldHelper", &[("api/legacy/harness/OldHelper.txt", 1, 9)]);
    api.socket("OldHelper");
    let repo = world.kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[APPROVES, REFUNDS]));
}

// behavior-alpha-14-planning: A guarding rule without planted cases still lets its finder narrow
#[test]
fn a_guard_without_planted_cases_narrows() {
    let repo = guarded_payouts().kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[]));
}

// Library areas

// behavior-alpha-14-planning: An edit of the slice that offers the route a need in a library area calls owes the Checks whose code part holds the unit of the need
#[test]
fn a_need_in_a_library_owes_after_an_edit_of_the_offering_slice() {
    let repo = library_need_world().kept();
    assert_eq!(narrowed_after(&repo, REFUND_FILE), checks(&[REFUNDS, SCHEDULES]));
}

// behavior-alpha-14-planning: A need in a library area whose address only an offer of a library area would meet leaves its Check unnarrowed, with the reason `unnarrowed, no offer`
#[test]
fn a_need_that_only_a_library_offers_leaves_the_check_unnarrowed() {
    let repo = library_offer_world().kept();
    assert_eq!(narrowed_after(&repo, CANCEL_FILE), checks(&[SCHEDULES]));
}

// behavior-alpha-14-planning: A need in a library area whose address only an offer of a library area would meet leaves its Check unnarrowed, with the reason `unnarrowed, no offer`
#[test]
fn such_a_check_is_owed_with_the_reason_no_offer() {
    let repo = library_offer_world().kept();
    repo.append(CANCEL_FILE, "one more line\n");
    let status = repo.status_json();
    let check = &status_checks(&status)[SCHEDULES];
    let reasons: Vec<&str> = check["owed_by"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry["reason"].as_str())
        .collect();
    assert_eq!(reasons, ["unnarrowed, no offer"], "{check:#}");
}
