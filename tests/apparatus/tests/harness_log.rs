//! Step 34 of docs/increments/alpha-14-planning.md, the rows of the core: `links` in `result-1`,
//! the findings of `azimuth structure lint` and the Checks that do not narrow. The builder is
//! `test-graph-builder`, which prints the document a test wrote, and the runner is
//! `text-suite-adapter`, whose `link:` lines stand for what a context library records.
//!
//! The records of the links that a run keeps are known to planning only after that run, so a test
//! runs twice before it edits: the second run keeps each Check on the inputs that the links of the
//! first one give it.

use azimuth_tests::*;
use serde_json::Value;

const APPROVAL: &str = "approval-is-recorded";
const REFUND: &str = "refund-is-recorded";
/// Its id sorts first and its test reaches nothing, so the floor of the suite lands on it.
const FLOOR: &str = "a-api-answers";

const APPROVAL_TEST: &str = "approves_a_pending_payout";
const REFUND_TEST: &str = "refunds_a_sent_payout";
const APPROVAL_FILE: &str = "api/tests/approves_a_pending_payout.txt";

const APPROVE: &str = "api: POST /api/payouts/{id}/approve";
const REFUND_ROUTE: &str = "api: POST /api/payouts/{id}/refund";
const SHOW: &str = "api: GET /api/payouts/{id}";
const HISTORY: &str = "api: GET /api/payouts/{id}/history";
const GRPC: &str = "api: payouts.v1.Payouts/Approve";

const REFUND_SLICE: &str = "api/Payouts/RefundPayout.txt";
const SHOW_SLICE: &str = "api/Payouts/ShowPayout.txt";

const UNIT_TEXT: &str = "first line\nsecond line\nthird line\n";
const FIRST_LINE: u64 = 2;

struct World {
    /// The routes that the approval test is read to need.
    approval_needs: Vec<&'static str>,
    /// The routes that `PayoutHarness` is read to need. The approval test references it.
    harness_needs: Vec<&'static str>,
    /// `(kind, address)` of each link that the host serves during the approval test.
    approval_links: Vec<(&'static str, &'static str)>,
    refund_links: Vec<(&'static str, &'static str)>,
}

/// The approval test sends the request that it is read to send, and so does the refund test.
fn payouts() -> World {
    World {
        approval_needs: vec![APPROVE],
        harness_needs: Vec::new(),
        approval_links: vec![("route", APPROVE)],
        refund_links: vec![("route", REFUND_ROUTE)],
    }
}

/// The approval test also sends a request that no finder reads.
fn with_an_unread_call() -> World {
    let mut world = payouts();
    world.approval_links.push(("route", SHOW));
    world
}

fn without_a_log() -> World {
    let mut world = payouts();
    world.approval_links.clear();
    world.refund_links.clear();
    world
}

fn test_text(check: &str, links: &[(&str, &str)]) -> String {
    let mut text = format!("# A test of the payouts API.\n# Check: {check}\noutcome: passed\n");
    for (kind, address) in links {
        text.push_str(&format!("link: {kind} {address}\n"));
    }
    text
}

fn slice(name: &str) -> Value {
    json!({ "name": name, "kind": "slice", "role": "operation",
        "files": [{ "file": format!("api/Payouts/{name}.txt"), "first_line": 1, "last_line": 3 }] })
}

impl World {
    fn document(&self) -> Value {
        let harness = "api/harness/PayoutHarness.txt";
        let mut units = vec![slice("ApprovePayout"), slice("RefundPayout"), slice("ShowPayout")];
        // An apparatus unit that no test reaches would be a finding of its own.
        if !self.harness_needs.is_empty() {
            units.push(json!({ "name": "PayoutHarness", "kind": "harness", "role": "apparatus",
                "files": [{ "file": harness, "first_line": 1, "last_line": 3 }] }));
        }
        let offers: Vec<Value> = [
            ("ApprovePayout", "POST /api/payouts/{id}/approve"),
            ("RefundPayout", "POST /api/payouts/{id}/refund"),
            ("ShowPayout", "GET /api/payouts/{id}"),
        ]
        .iter()
        .map(|(unit, address)| {
            json!({ "unit": unit, "kind": "route", "address": address,
                "file": format!("api/Payouts/{unit}.txt"), "line": 2 })
        })
        .collect();
        let mut needs: Vec<Value> = self
            .harness_needs
            .iter()
            .map(|address| json!({ "unit": "PayoutHarness", "kind": "route", "address": address, "file": harness, "line": 2 }))
            .collect();
        let mut references = Vec::new();
        let mut tests = Vec::new();
        let refund_needs = vec![REFUND_ROUTE];
        // Reaches `ShowPayout`, which would else be a finding as unreached code.
        let floor_needs = vec![SHOW];
        for (unit, own, harnessed) in [
            (APPROVAL_TEST, &self.approval_needs, !self.harness_needs.is_empty()),
            (REFUND_TEST, &refund_needs, false),
            ("answers", &floor_needs, false),
        ] {
            let file = format!("api/tests/{unit}.txt");
            units.push(json!({ "name": unit, "kind": "test", "role": "test",
                "files": [{ "file": file, "first_line": FIRST_LINE, "last_line": 9 }] }));
            needs.extend(own.iter().map(|address| {
                json!({ "unit": unit, "kind": "route", "address": address, "file": file, "line": 3 })
            }));
            let mut used = Vec::new();
            if harnessed {
                used.push(json!({ "to": "PayoutHarness", "member": "Run" }));
                references.push(json!({ "from": unit, "to": "PayoutHarness", "member": "Run", "file": file, "line": 3 }));
            }
            tests.push(json!({ "unit": unit, "file": file, "first_line": FIRST_LINE, "last_line": 9,
                "references": used, "needs": own, "unread": [] }));
        }
        graph_document(json!({
            "units": units,
            "references": references,
            "needs": needs,
            "offers": offers,
            "tests": tests,
            "unread": [],
            "unclaimed": [],
            "unreadable": [],
        }))
    }

    /// The repository, committed. No Check has run.
    fn repository(&self) -> Repo {
        let repo = Repo::in_new_folder("payouts", "main");
        let project = format!(
            "cli = \"{}\"\n\n[[repository]]\nname = \"payouts\"\ntarget = \"main\"\n\n[[component]]\nname = \"api\"\nareas = [\"api\"]\n\n[[area]]\nname = \"model\"\nrepository = \"payouts\"\n\n[[area]]\nname = \"api\"\nrepository = \"payouts\"\n\n[[suite]]\nname = \"api-tests\"\narea = \"api\"\npath = \"api/tests\"\nadapter = \"text-suite-adapter\"\nmarker = \"# Check: <id>\"\nneeds = []\nstarts = [\"api\"]\nloads = []\n",
            cli_version()
        );
        let graph = repo.beside("api.json");
        let kinds: String = [
            ("slice", "Payouts", "operation"),
            ("harness", "harness", "apparatus"),
            ("test", "tests", "test"),
        ]
        .iter()
        .map(|(kind, folder, role)| {
            format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"**/{folder}/{{Name}}.txt\" }}\nunit_name = \"{{Name}}\"\n")
        })
        .collect();
        repo.write(PROJECT_FILE, &project);
        repo.write(
            REPOSITORY_FILE,
            "model_repository = \"payouts\"\nname = \"payouts\"\n\n[[area]]\nname = \"model\"\nmounts = [\"azimuth\"]\n\n[[area]]\nname = \"api\"\nmounts = [\"api\"]\nprofile = \"azimuth/structure/api.toml\"\n",
        );
        repo.write(
            "azimuth/structure/api.toml",
            &format!(
                "managed = [\"api\"]\nlink_kinds = [\"grpc\"]\n\n{}{kinds}",
                graph_builder_table(&format!("--document {}", graph.display()))
            ),
        );
        repo.write_graph("api.json", &self.document());
        for name in ["ApprovePayout", "RefundPayout", "ShowPayout"] {
            repo.write(&format!("api/Payouts/{name}.txt"), UNIT_TEXT);
        }
        if !self.harness_needs.is_empty() {
            repo.write("api/harness/PayoutHarness.txt", UNIT_TEXT);
        }
        repo.write(APPROVAL_FILE, &test_text(APPROVAL, &self.approval_links));
        repo.write(&format!("api/tests/{REFUND_TEST}.txt"), &test_text(REFUND, &self.refund_links));
        repo.write("api/tests/answers.txt", &test_text(FLOOR, &[]));
        let mut intent = "# Payouts\n\nMoney that a seller is owed.\n\n### Requirement: payouts-are-handled\nThe product handles a payout.\nReason: a seller waits for the money.\n".to_string();
        let mut verification = "### Requirement: payouts-are-handled\n".to_string();
        for check in [FLOOR, APPROVAL, REFUND] {
            intent.push_str(&format!("\n#### Scenario: {check}\nA payout is asked for.\nThe product answers.\n"));
            verification.push_str(&format!(
                "#### Scenario: {check}\n- Check: {check}\n  Suite: api-tests\n  The product answers for {check}.\n\n"
            ));
        }
        repo.write("azimuth/capabilities/payouts/intent.md", &intent);
        repo.write("azimuth/capabilities/payouts/verification.md", &verification);
        repo.write(".azimuth/.gitignore", "*\n");
        repo.commit_all("the payouts product");
        repo
    }

    /// Every Check run once, so the store holds the links of each.
    fn run_once(&self) -> Repo {
        let repo = self.repository();
        repo.run_json(&[], 0);
        repo
    }

    fn kept(&self) -> Repo {
        let repo = self.run_once();
        repo.run_json(&[], 0);
        repo
    }
}

fn edit(repo: &Repo, file: &str) {
    repo.replace(file, "second line", "another second line");
}

fn state(repo: &Repo, check: &str) -> String {
    repo.check_show(check)["state"].as_str().unwrap_or_default().to_string()
}

fn reasons(repo: &Repo, check: &str) -> Vec<String> {
    let document = repo.check_show(check);
    document["owed_by"]
        .as_array()
        .map(|entries| entries.iter().filter_map(|entry| entry["reason"].as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// The findings of `azimuth structure lint`, whatever its status.
fn findings(repo: &Repo) -> Vec<Value> {
    let output = repo.azimuth(&["structure", "lint", "--json"]);
    let document = output.json();
    assert_eq!(document["format"], "structure-lint-1", "{}", output.text());
    document["findings"].as_array().cloned().expect("a list of findings")
}

fn message(finding: &Value) -> &str {
    finding["message"].as_str().unwrap_or_default()
}

/// The findings that name a link by its address.
fn naming(findings: &[Value], address: &str) -> Vec<Value> {
    findings.iter().filter(|finding| message(finding).contains(address)).cloned().collect()
}

/// The one finding that names the address. Fails when there is none or more than one.
fn the_finding(findings: &[Value], address: &str) -> Value {
    let named = naming(findings, address);
    assert_eq!(named.len(), 1, "findings that name `{address}`: {findings:#?}");
    named[0].clone()
}

/// The one result of a Check after one run.
fn result_of(repo: &Repo, check: &str) -> Value {
    repo.result_of(check)
}

fn entry_of(record: &Value, test: &str) -> Value {
    record["body"]["links"]
        .as_array()
        .unwrap_or_else(|| panic!("the result holds no `links`: {record:#}"))
        .iter()
        .find(|entry| entry["test"] == test)
        .cloned()
        .unwrap_or_else(|| panic!("no links of `{test}`: {record:#}"))
}

// The result

// behavior-alpha-14-planning: `result-1` keeps `links` in its body
#[test]
fn result_1_keeps_links_in_its_body() {
    let repo = with_an_unread_call().run_once();
    assert_eq!(
        entry_of(&result_of(&repo, APPROVAL), APPROVAL_TEST),
        json!({ "test": APPROVAL_TEST, "links": [
            { "kind": "route", "address": APPROVE },
            { "kind": "route", "address": SHOW },
        ] })
    );
}

// behavior-alpha-14-planning: A report with `links` and a result with `links` keep the formats `adapter-report-1` and `result-1`
#[test]
fn a_result_with_links_keeps_the_format_result_1() {
    let repo = payouts().run_once();
    let record = result_of(&repo, APPROVAL);
    assert_eq!(
        (record["format"].clone(), record["body"]["links"].is_array()),
        (json!("result-1"), true),
        "{record:#}"
    );
}

// The finding

// behavior-alpha-14-planning: `azimuth structure lint` reports a link of a result that no need finder read from the test, from its apparatus or from the code it reaches, and names the test and the link
#[test]
fn lint_names_the_test_and_the_unread_link() {
    let repo = with_an_unread_call().run_once();
    let finding = the_finding(&findings(&repo), SHOW);
    assert!(message(&finding).contains(APPROVAL_TEST), "{finding:#}");
}

// behavior-alpha-14-planning: The finding of an unread link names the file and the first line of the test
#[test]
fn the_finding_stands_at_the_first_line_of_the_test() {
    let repo = with_an_unread_call().run_once();
    let finding = the_finding(&findings(&repo), SHOW);
    assert_eq!(
        (finding["file"].clone(), finding["line"].clone()),
        (json!(APPROVAL_FILE), json!(FIRST_LINE)),
        "{finding:#}"
    );
}

// behavior-alpha-14-planning: Inside a managed folder the finding of an unread link stops the merge
#[test]
fn an_unread_link_stops_the_merge_in_a_managed_folder() {
    let repo = with_an_unread_call().run_once();
    let finding = the_finding(&findings(&repo), SHOW);
    assert_eq!(finding["stops_merge"], true, "{finding:#}");
    repo.azimuth(&["structure", "lint"]).expect_status(1);
}

// behavior-alpha-14-planning: A link that a need finder read, from the test or from apparatus it reaches, gives no finding
#[test]
fn a_link_that_the_test_is_read_to_need_gives_no_finding() {
    let repo = with_an_unread_call().run_once();
    let findings = findings(&repo);
    the_finding(&findings, SHOW);
    assert_eq!(naming(&findings, APPROVE), Vec::<Value>::new(), "{findings:#?}");
}

// behavior-alpha-14-planning: A link that a need finder read, from the test or from apparatus it reaches, gives no finding
#[test]
fn a_link_that_reached_apparatus_is_read_to_need_gives_no_finding() {
    let mut world = with_an_unread_call();
    world.harness_needs = vec![SHOW];
    world.approval_links.push(("route", HISTORY));
    let repo = world.run_once();
    let findings = findings(&repo);
    the_finding(&findings, HISTORY);
    assert_eq!(findings.len(), 1, "{findings:#?}");
}

/// The findings of a world whose approval test is read to need `need`, sends the approval, which
/// the host holds as a route with a parameter, and sends one request that no finder reads.
fn findings_with_the_need(need: &'static str) -> Vec<Value> {
    let mut world = with_an_unread_call();
    world.approval_needs = vec![need];
    findings(&world.run_once())
}

// behavior-alpha-14-planning: A need with a fixed segment reads a link whose segment is a parameter
#[test]
fn a_need_with_a_fixed_segment_reads_the_link() {
    let findings = findings_with_the_need("api: POST /api/payouts/42/approve");
    the_finding(&findings, SHOW);
    assert_eq!(naming(&findings, "/approve"), Vec::<Value>::new(), "{findings:#?}");
}

// behavior-alpha-14-planning: A need with a hole reads a link whose segment is a parameter
#[test]
fn a_need_with_a_hole_reads_the_link() {
    let findings = findings_with_the_need("api: POST /api/payouts/{}/approve");
    the_finding(&findings, SHOW);
    assert_eq!(naming(&findings, "/approve"), Vec::<Value>::new(), "{findings:#?}");
}

// Planning

// behavior-alpha-14-planning: The Checks of a test with such a link are owed by every edit
#[test]
fn an_edit_that_the_test_does_not_reach_owes_its_check() {
    let repo = with_an_unread_call().kept();
    edit(&repo, REFUND_SLICE);
    assert_eq!(state(&repo, APPROVAL), "owed");
}

// behavior-alpha-14-planning: Their reason is `unnarrowed, unseen call`
#[test]
fn the_reason_is_unnarrowed_unseen_call() {
    let repo = with_an_unread_call().kept();
    edit(&repo, REFUND_SLICE);
    assert_eq!(reasons(&repo, APPROVAL), ["unnarrowed, unseen call"]);
}

// behavior-alpha-14-planning: A Check whose other tests have no such link narrows as before
#[test]
fn a_check_of_a_test_without_an_unread_link_stays_narrowed() {
    let repo = with_an_unread_call().kept();
    edit(&repo, SHOW_SLICE);
    assert_eq!(
        [state(&repo, APPROVAL), state(&repo, REFUND)],
        ["owed", "kept"]
    );
}

// behavior-alpha-14-planning: Once a `[[need]]` entry reads the call, the Check narrows again
#[test]
fn a_check_narrows_once_the_call_is_read() {
    let mut world = with_an_unread_call();
    let repo = world.kept();
    edit(&repo, REFUND_SLICE);
    assert_eq!(state(&repo, APPROVAL), "owed", "the unread call owes it");
    world.approval_needs.push(SHOW);
    repo.write_graph("api.json", &world.document());
    repo.run_json(&[], 0);
    repo.replace(REFUND_SLICE, "another second line", "a third second line");
    assert_eq!(state(&repo, APPROVAL), "kept");
}

// behavior-alpha-14-planning: The passed result of the test stays passed
#[test]
fn guard_the_passed_result_of_a_test_with_an_unread_link_stays_passed() {
    let repo = with_an_unread_call().run_once();
    assert_eq!(result_of(&repo, APPROVAL)["body"]["outcome"], "passed");
}

// The latest result

/// The latest result of the approval Check holds only the link that the finder reads, and an older
/// one holds the unread link too.
fn with_an_older_unread_link() -> Repo {
    let repo = with_an_unread_call().run_once();
    the_finding(&findings(&repo), SHOW);
    repo.replace(APPROVAL_FILE, &format!("link: route {SHOW}\n"), "");
    repo.run_json(&[], 0);
    repo
}

// behavior-alpha-14-planning: Structure lint and planning read the links of the latest result of each Check, so a link of an older result alone counts for nothing
#[test]
fn lint_reads_no_link_of_an_older_result() {
    let repo = with_an_older_unread_link();
    assert_eq!(naming(&findings(&repo), SHOW), Vec::<Value>::new());
}

// behavior-alpha-14-planning: Structure lint and planning read the links of the latest result of each Check, so a link of an older result alone counts for nothing
#[test]
fn planning_reads_no_link_of_an_older_result() {
    let repo = with_an_older_unread_link();
    // The latest result was run on the inputs that the older links gave.
    repo.run_json(&[], 0);
    edit(&repo, REFUND_SLICE);
    assert_eq!(state(&repo, APPROVAL), "kept");
}

// No log

// behavior-alpha-14-planning: A suite whose results hold no `links` gets one line from structure lint
#[test]
fn a_suite_without_a_harness_log_gets_one_line() {
    let repo = without_a_log().run_once();
    let output = repo.azimuth(&["structure", "lint"]);
    output.expect_status(0);
    let lines: Vec<&str> = output
        .stdout
        .lines()
        .filter(|line| line.contains("harness log"))
        .collect();
    assert_eq!(lines.len(), 1, "{}", output.text());
    assert!(lines[0].contains("api-tests"), "{}", output.text());
}

// behavior-alpha-14-planning: Its Checks still narrow by the finders
#[test]
fn guard_checks_without_a_harness_log_still_narrow() {
    let repo = without_a_log().run_once();
    edit(&repo, REFUND_SLICE);
    assert_eq!(state(&repo, APPROVAL), "kept");
}

// A published kind

/// The host also serves a gRPC method during the approval test, and no entry reads gRPC calls.
fn with_an_unread_grpc_call() -> World {
    let mut world = payouts();
    world.approval_links.push(("grpc", GRPC));
    world
}

// behavior-alpha-14-planning: A gRPC link with no `[[need]]` entry of the kind `grpc` leaves its test's Checks unnarrowed, and the finding names the missing finder
#[test]
fn an_unread_grpc_link_leaves_the_check_unnarrowed() {
    let repo = with_an_unread_grpc_call().kept();
    edit(&repo, REFUND_SLICE);
    assert_eq!(reasons(&repo, APPROVAL), ["unnarrowed, unseen call"]);
}

// behavior-alpha-14-planning: A gRPC link with no `[[need]]` entry of the kind `grpc` leaves its test's Checks unnarrowed, and the finding names the missing finder
#[test]
fn the_finding_names_the_missing_finder_of_grpc() {
    let repo = with_an_unread_grpc_call().run_once();
    let finding = the_finding(&findings(&repo), GRPC);
    for wanted in [APPROVAL_TEST, "grpc", "need"] {
        assert!(message(&finding).contains(wanted), "no `{wanted}`: {finding:#}");
    }
}

// A second host in the test process

const NOTIFY: &str = "partners: POST /api/partners/{id}/notifications";
const NOTIFY_SLICE: &str = "partners/Payouts/NotifyPartner.txt";
const REJECT_TEST: &str = "rejects_a_paid_payout";
const HEARTBEAT: &str = "api/Root/PartnerHeartbeat.txt";

/// `api-tests` starts `api` and `partners`, and the approval test sends the approval, during which
/// `api` notifies `partners`.
struct Hosts {
    /// The unit of `api` that is read to call `partners`: `ApprovePayout` or the global
    /// `PartnerHeartbeat`.
    caller: &'static str,
    /// Whether the builder could not read the call of the approval test.
    unread: bool,
    /// Whether the approval Check has a second test, which reaches only the refund slice and during
    /// which `partners` is notified too.
    second_test: bool,
}

fn with_partners() -> Hosts {
    Hosts { caller: "ApprovePayout", unread: false, second_test: false }
}

fn host_unit(area: &str, folder: &str, kind: &str, role: &str, name: &str) -> Value {
    json!({ "name": name, "kind": kind, "role": role,
        "files": [{ "file": format!("{area}/{folder}/{name}.txt"), "first_line": 1, "last_line": 3 }] })
}

fn offer(area: &str, unit: &str, address: &str) -> Value {
    json!({ "unit": unit, "kind": "route", "address": address,
        "file": format!("{area}/Payouts/{unit}.txt"), "line": 2 })
}

impl Hosts {
    /// `(name, check, needs, links)` of each test.
    fn tests(&self) -> Vec<(&'static str, &'static str, Vec<&'static str>, Vec<&'static str>)> {
        let needs = if self.unread { Vec::new() } else { vec![APPROVE] };
        let mut tests = vec![
            (APPROVAL_TEST, APPROVAL, needs, vec![APPROVE, NOTIFY]),
            (REFUND_TEST, REFUND, vec![REFUND_ROUTE], vec![REFUND_ROUTE]),
            ("answers", FLOOR, Vec::new(), Vec::new()),
        ];
        if self.second_test {
            tests.push((REJECT_TEST, APPROVAL, vec![REFUND_ROUTE], vec![REFUND_ROUTE, NOTIFY]));
        }
        tests
    }

    fn api_document(&self) -> Value {
        let mut units = vec![
            host_unit("api", "Payouts", "slice", "operation", "ApprovePayout"),
            host_unit("api", "Payouts", "slice", "operation", "RefundPayout"),
        ];
        let file = if self.caller == "ApprovePayout" {
            "api/Payouts/ApprovePayout.txt"
        } else {
            units.push(host_unit("api", "Root", "root", "global", self.caller));
            HEARTBEAT
        };
        let mut needs = vec![json!({ "unit": self.caller, "kind": "route", "address": NOTIFY, "file": file, "line": 2 })];
        let mut tests = Vec::new();
        let mut unread = Vec::new();
        for (name, _, own, _) in self.tests() {
            let file = format!("api/tests/{name}.txt");
            units.push(json!({ "name": name, "kind": "test", "role": "test",
                "files": [{ "file": file, "first_line": FIRST_LINE, "last_line": 9 }] }));
            needs.extend(own.iter().map(|address| {
                json!({ "unit": name, "kind": "route", "address": address, "file": file, "line": 3 })
            }));
            let mut unread_of_test = Vec::new();
            if self.unread && name == APPROVAL_TEST {
                unread_of_test.push(json!({ "file": file, "line": 3 }));
                unread.push(json!({ "unit": name, "file": file, "line": 3, "reason": "the route is built" }));
            }
            tests.push(json!({ "unit": name, "file": file, "first_line": FIRST_LINE, "last_line": 9,
                "references": [], "needs": own, "unread": unread_of_test }));
        }
        graph_document(json!({
            "units": units,
            "references": [],
            "needs": needs,
            "offers": [
                offer("api", "ApprovePayout", "POST /api/payouts/{id}/approve"),
                offer("api", "RefundPayout", "POST /api/payouts/{id}/refund"),
            ],
            "tests": tests,
            "unread": unread,
            "unclaimed": [],
            "unreadable": [],
        }))
    }

    fn partners_document() -> Value {
        graph_document(json!({
            "units": [host_unit("partners", "Payouts", "slice", "operation", "NotifyPartner")],
            "references": [],
            "needs": [],
            "offers": [offer("partners", "NotifyPartner", "POST /api/partners/{id}/notifications")],
            "tests": [],
            "unread": [],
            "unclaimed": [],
            "unreadable": [],
        }))
    }

    /// The repository, committed. No Check has run.
    fn repository(&self) -> Repo {
        let repo = Repo::in_new_folder("payouts", "main");
        let project = format!(
            "cli = \"{}\"\n\n[[repository]]\nname = \"payouts\"\ntarget = \"main\"\n\n[[component]]\nname = \"api\"\nareas = [\"api\"]\n\n[[component]]\nname = \"partners\"\nareas = [\"partners\"]\n\n[[area]]\nname = \"model\"\nrepository = \"payouts\"\n\n[[area]]\nname = \"api\"\nrepository = \"payouts\"\n\n[[area]]\nname = \"partners\"\nrepository = \"payouts\"\n\n[[suite]]\nname = \"api-tests\"\narea = \"api\"\npath = \"api/tests\"\nadapter = \"text-suite-adapter\"\nmarker = \"# Check: <id>\"\nneeds = []\nstarts = [\"api\", \"partners\"]\nloads = []\n",
            cli_version()
        );
        let kinds: String = [("slice", "Payouts", "operation"), ("root", "Root", "global"), ("test", "tests", "test")]
            .iter()
            .map(|(kind, folder, role)| {
                format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"**/{folder}/{{Name}}.txt\" }}\nunit_name = \"{{Name}}\"\n")
            })
            .collect();
        repo.write(PROJECT_FILE, &project);
        repo.write(
            REPOSITORY_FILE,
            "model_repository = \"payouts\"\nname = \"payouts\"\n\n[[area]]\nname = \"model\"\nmounts = [\"azimuth\"]\n\n[[area]]\nname = \"api\"\nmounts = [\"api\"]\nprofile = \"azimuth/structure/api.toml\"\n\n[[area]]\nname = \"partners\"\nmounts = [\"partners\"]\nprofile = \"azimuth/structure/partners.toml\"\n",
        );
        for (area, document) in [("api", self.api_document()), ("partners", Self::partners_document())] {
            let graph = repo.beside(&format!("{area}.json"));
            repo.write(
                &format!("azimuth/structure/{area}.toml"),
                &format!(
                    "managed = [\"{area}\"]\n\n{}{kinds}",
                    graph_builder_table(&format!("--document {}", graph.display()))
                ),
            );
            repo.write_graph(&format!("{area}.json"), &document);
        }
        for file in ["api/Payouts/ApprovePayout.txt", REFUND_SLICE, NOTIFY_SLICE] {
            repo.write(file, UNIT_TEXT);
        }
        if self.caller != "ApprovePayout" {
            repo.write(HEARTBEAT, UNIT_TEXT);
        }
        for (name, check, _, links) in self.tests() {
            let links: Vec<(&str, &str)> = links.iter().map(|address| ("route", *address)).collect();
            repo.write(&format!("api/tests/{name}.txt"), &test_text(check, &links));
        }
        let mut intent = "# Payouts\n\nMoney that a seller is owed.\n\n### Requirement: payouts-are-handled\nThe product handles a payout.\nReason: a seller waits for the money.\n".to_string();
        let mut verification = "### Requirement: payouts-are-handled\n".to_string();
        for check in [FLOOR, APPROVAL, REFUND] {
            intent.push_str(&format!("\n#### Scenario: {check}\nA payout is asked for.\nThe product answers.\n"));
            verification.push_str(&format!(
                "#### Scenario: {check}\n- Check: {check}\n  Suite: api-tests\n  The product answers for {check}.\n\n"
            ));
        }
        repo.write("azimuth/capabilities/payouts/intent.md", &intent);
        repo.write("azimuth/capabilities/payouts/verification.md", &verification);
        repo.write(".azimuth/.gitignore", "*\n");
        repo.commit_all("the payouts product");
        repo
    }

    fn run_once(&self) -> Repo {
        let repo = self.repository();
        repo.run_json(&[], 0);
        repo
    }

    fn kept(&self) -> Repo {
        let repo = self.run_once();
        repo.run_json(&[], 0);
        repo
    }
}

// behavior-alpha-14-planning: A link of a second host in the test process that a need finder read in the code of the first host gives no finding: a test starts `api` and `partners`, and `ApprovePayout` calls `partners`
#[test]
fn a_link_to_a_second_host_read_in_the_first_gives_no_finding() {
    let findings = findings(&with_partners().run_once());
    assert_eq!(naming(&findings, NOTIFY), Vec::<Value>::new(), "{findings:#?}");
}

// behavior-alpha-14-planning: The Checks of that test narrow
#[test]
fn a_check_of_a_test_with_a_link_to_a_second_host_narrows() {
    let repo = with_partners().kept();
    edit(&repo, REFUND_SLICE);
    assert_eq!(
        [state(&repo, APPROVAL), state(&repo, REFUND)],
        ["kept", "owed"],
        "{:?}",
        reasons(&repo, APPROVAL)
    );
}

// behavior-alpha-14-planning: The unit of `partners` that offers the route joins the code part of those Checks
#[test]
fn the_offering_unit_of_the_second_host_joins_the_code_part() {
    let repo = with_partners().kept();
    edit(&repo, NOTIFY_SLICE);
    assert_eq!(reasons(&repo, APPROVAL), ["reached"]);
    assert_eq!(state(&repo, REFUND), "kept");
}

// behavior-alpha-14-planning: A link that a need finder read in global code of a component that the suite starts gives no finding
#[test]
fn a_link_read_in_global_code_gives_no_finding() {
    let world = Hosts { caller: "PartnerHeartbeat", ..with_partners() };
    let findings = findings(&world.run_once());
    assert_eq!(naming(&findings, NOTIFY), Vec::<Value>::new(), "{findings:#?}");
}

// behavior-alpha-14-planning: A need in a unit that only another test of the same Check reaches reads no link of this test
#[test]
fn a_need_reached_by_another_test_of_the_check_reads_no_link() {
    let world = Hosts { second_test: true, ..with_partners() };
    let findings = findings(&world.run_once());
    let finding = the_finding(&findings, NOTIFY);
    assert!(message(&finding).contains(REJECT_TEST), "{finding:#}");
}

// behavior-alpha-14-planning: When the builder cannot read a test's call, a link that a finder read only in the unit that the call reaches at run time is still a finding
#[test]
fn a_link_read_only_behind_an_unread_call_is_a_finding() {
    let world = Hosts { unread: true, ..with_partners() };
    let findings = findings(&world.run_once());
    for address in [APPROVE, NOTIFY] {
        let finding = the_finding(&findings, address);
        assert!(message(&finding).contains(APPROVAL_TEST), "{finding:#}");
    }
}
