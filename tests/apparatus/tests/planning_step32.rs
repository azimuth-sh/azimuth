//! Step 32 of docs/increments/alpha-14-planning.md: why a Check is owed. The builder is
//! `test-graph-builder`, which prints the document a test wrote.
//!
//! Each test keeps every Check by one run, changes one or two files and reads `owed_by` from
//! `azimuth check show` or `azimuth status`. Every suite has a Check whose id sorts first and whose
//! test reaches nothing, so that the floor of the suite lands on it.
//!
//! The order of the entries, of their files and of their units is not fixed by the design, so the
//! tests sort them.

use std::collections::BTreeMap;

use azimuth_tests::*;
use serde_json::Value;

const APPROVAL: &str = "approval-is-recorded";
const REFUND: &str = "refund-is-recorded";
const API_FLOOR: &str = "a-api-answers";
const WEBSITE_PAGE: &str = "payout-page-is-shown";
const WEBSITE_FLOOR: &str = "a-website-answers";
const SENDING: &str = "payouts-are-sent";
const WORKER_FLOOR: &str = "a-worker-answers";

const APPROVE_ROUTE: &str = "api: POST /api/payouts/{id}/approve";
const REFUND_ROUTE: &str = "api: POST /api/payouts/{id}/refund";
const PAGE_ROUTE: &str = "website: GET /payouts/{id}";

/// Each kind with its folder and its role. The kind of the migrations is added only where a test
/// asks for it.
const KINDS: [(&str, &str, &str); 9] = [
    ("slice", "Payouts", "operation"),
    ("policy", "Policies", "private"),
    ("shared", "Shared", "shared"),
    ("root", "Root", "global"),
    ("test", "tests", "test"),
    ("harness", "harness", "apparatus"),
    ("sample", "Samples", "other"),
    ("legacy", "Legacy", "shared"),
    ("setup", "setup", "setup"),
];
const MIGRATION_KIND: &str = "\n[[kind]]\nname = \"migration\"\nrole = \"global\"\nschema = true\nmatch = { path = \"**/Migrations/{Name}.txt\" }\nunit_name = \"{Name}\"\n";

const UNIT_TEXT: &str = "first line\nsecond line\nthird line\n";

fn folder_of(kind: &str) -> &'static str {
    if kind == "migration" {
        return "Migrations";
    }
    KINDS
        .iter()
        .find(|(known, ..)| *known == kind)
        .unwrap_or_else(|| panic!("no kind `{kind}`"))
        .1
}

fn role_of(kind: &str) -> &'static str {
    if kind == "migration" {
        return "global";
    }
    KINDS
        .iter()
        .find(|(known, ..)| *known == kind)
        .unwrap_or_else(|| panic!("no kind `{kind}`"))
        .2
}

/// The file of a unit, given as `kind:Name`, under the mount of its area.
fn file_of(area: &str, spec: &str) -> String {
    let (kind, name) = spec.split_once(':').expect("kind:Name");
    format!("{area}/{}/{name}.txt", folder_of(kind))
}

fn unit(area: &str, spec: &str) -> Value {
    let (kind, name) = spec.split_once(':').expect("kind:Name");
    json!({ "name": name, "kind": kind, "role": role_of(kind),
        "files": [{ "file": file_of(area, spec), "first_line": 1, "last_line": 3 }] })
}

fn name_of(spec: &str) -> &str {
    spec.split_once(':').expect("kind:Name").1
}

struct Area {
    name: &'static str,
    repository: &'static str,
    /// Whether the area has a structure profile with the test builder.
    profile: bool,
    managed: Option<Vec<&'static str>>,
    units: Vec<&'static str>,
    /// `(from, to)`, both `kind:Name` of this area.
    references: Vec<(&'static str, &'static str)>,
    /// `(from, area of the used code, used unit)`.
    across: Vec<(&'static str, &'static str, &'static str)>,
    /// `(unit, address)`, the address with its component.
    needs: Vec<(&'static str, &'static str)>,
    /// `(unit, address)`, the address without a component.
    offers: Vec<(&'static str, &'static str)>,
    unclaimed: Vec<&'static str>,
    unreadable: Vec<&'static str>,
    /// Files that are in no unit and are written as they stand.
    loose: Vec<&'static str>,
    /// Further tables of the structure profile.
    further: String,
    schema: bool,
    fails: bool,
    /// Units that the builder reports once their file is there.
    later: Vec<&'static str>,
}

fn area(name: &'static str) -> Area {
    Area {
        name,
        repository: "payouts",
        profile: true,
        managed: Some(vec![name]),
        units: Vec::new(),
        references: Vec::new(),
        across: Vec::new(),
        needs: Vec::new(),
        offers: Vec::new(),
        unclaimed: Vec::new(),
        unreadable: Vec::new(),
        loose: Vec::new(),
        further: String::new(),
        schema: false,
        fails: false,
        later: Vec::new(),
    }
}

fn plain_area(name: &'static str) -> Area {
    Area {
        profile: false,
        managed: None,
        loose: vec!["readme.txt"],
        ..area(name)
    }
}

struct Suite {
    name: &'static str,
    area: &'static str,
    path: String,
    starts: Vec<&'static str>,
    loads: Vec<&'static str>,
}

/// One test in its own file, marked for one Check.
struct Case {
    check: &'static str,
    suite: &'static str,
    references: Vec<&'static str>,
    needs: Vec<&'static str>,
    /// Whether the builder could not read a route of the test.
    unread: bool,
    /// Whether the builder could not read the file of the test.
    unreadable: bool,
}

fn case(check: &'static str, suite: &'static str) -> Case {
    Case {
        check,
        suite,
        references: Vec::new(),
        needs: Vec::new(),
        unread: false,
        unreadable: false,
    }
}

struct World {
    /// The name and the areas of each component.
    components: Vec<(&'static str, Vec<&'static str>)>,
    areas: Vec<Area>,
    suites: Vec<Suite>,
    cases: Vec<Case>,
    other_repository: Option<&'static str>,
}

fn suite(name: &'static str, area: &'static str, starts: &[&'static str]) -> Suite {
    Suite {
        name,
        area,
        path: format!("{area}/tests"),
        starts: starts.to_vec(),
        loads: Vec::new(),
    }
}

/// The components `api`, `website` and `worker`, each with a managed area and a suite.
fn payouts() -> World {
    let mut api = area("api");
    api.units = vec![
        "slice:ApprovePayout",
        "slice:RefundPayout",
        "policy:ApprovalPolicy",
    ];
    api.references = vec![("slice:ApprovePayout", "policy:ApprovalPolicy")];
    api.offers = vec![
        ("slice:ApprovePayout", "POST /api/payouts/{id}/approve"),
        ("slice:RefundPayout", "POST /api/payouts/{id}/refund"),
    ];
    let mut website = area("website");
    website.units = vec!["slice:PayoutPage"];
    website.offers = vec![("slice:PayoutPage", "GET /payouts/{id}")];
    let mut worker = area("worker");
    worker.units = vec!["slice:SendPayouts"];

    let mut approval = case(APPROVAL, "api-tests");
    approval.needs = vec![APPROVE_ROUTE];
    let mut refund = case(REFUND, "api-tests");
    refund.needs = vec![REFUND_ROUTE];
    let mut page = case(WEBSITE_PAGE, "website-tests");
    page.needs = vec![PAGE_ROUTE];
    let mut sending = case(SENDING, "worker-tests");
    sending.references = vec!["slice:SendPayouts"];

    World {
        components: vec![
            ("api", vec!["api"]),
            ("website", vec!["website"]),
            ("worker", vec!["worker"]),
        ],
        areas: vec![api, website, worker],
        suites: vec![
            suite("api-tests", "api", &["api"]),
            suite("website-tests", "website", &["website"]),
            suite("worker-tests", "worker", &["worker"]),
        ],
        cases: vec![
            case(API_FLOOR, "api-tests"),
            approval,
            refund,
            case(WEBSITE_FLOOR, "website-tests"),
            page,
            case(WORKER_FLOOR, "worker-tests"),
            sending,
        ],
        other_repository: None,
    }
}

fn list(items: &[&str]) -> String {
    items
        .iter()
        .map(|item| format!("\"{item}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The name of the unit of a test, which is also the name of its file.
fn test_name(check: &str) -> String {
    check.replace('-', "_")
}

impl World {
    fn area(&mut self, name: &str) -> &mut Area {
        self.areas
            .iter_mut()
            .find(|area| area.name == name)
            .unwrap_or_else(|| panic!("no area `{name}`"))
    }

    fn suite(&mut self, name: &str) -> &mut Suite {
        self.suites
            .iter_mut()
            .find(|suite| suite.name == name)
            .unwrap_or_else(|| panic!("no suite `{name}`"))
    }

    fn case(&mut self, check: &str) -> &mut Case {
        self.cases
            .iter_mut()
            .find(|case| case.check == check)
            .unwrap_or_else(|| panic!("no Check `{check}`"))
    }

    fn test_file(&self, case: &Case) -> String {
        let suite = self
            .suites
            .iter()
            .find(|suite| suite.name == case.suite)
            .expect("the suite of the Check");
        format!("{}/{}.txt", suite.path, test_name(case.check))
    }

    /// The area whose mount holds the folder of the suite.
    fn graph_area(&self, case: &Case) -> &str {
        self.test_file(case)
            .split('/')
            .next()
            .and_then(|mount| self.areas.iter().find(|area| area.name == mount))
            .expect("the area that holds the test")
            .name
    }

    fn document(&self, area: &Area) -> Value {
        let mut units: Vec<Value> = area.units.iter().map(|spec| unit(area.name, spec)).collect();
        let mut references: Vec<Value> = area
            .references
            .iter()
            .map(|(from, to)| {
                json!({ "from": name_of(from), "to": name_of(to), "member": "Run",
                    "file": file_of(area.name, from), "line": 2 })
            })
            .collect();
        references.extend(area.across.iter().map(|(from, into, to)| {
            json!({ "from": name_of(from), "to_file": file_of(into, to), "to_line": 2, "member": "Run",
                "file": file_of(area.name, from), "line": 2 })
        }));
        let mut needs: Vec<Value> = area
            .needs
            .iter()
            .map(|(from, address)| {
                json!({ "unit": name_of(from), "kind": "route", "address": address,
                    "file": file_of(area.name, from), "line": 2 })
            })
            .collect();
        let offers: Vec<Value> = area
            .offers
            .iter()
            .map(|(from, address)| {
                json!({ "unit": name_of(from), "kind": "route", "address": address,
                    "file": file_of(area.name, from), "line": 2 })
            })
            .collect();
        let mut tests = Vec::new();
        let mut unread = Vec::new();
        let mut unreadable: Vec<Value> = area
            .unreadable
            .iter()
            .map(|file| json!({ "file": file, "reason": "a brace is missing" }))
            .collect();
        for case in self.cases.iter().filter(|case| self.graph_area(case) == area.name) {
            let file = self.test_file(case);
            if case.unreadable {
                unreadable.push(json!({ "file": file, "reason": "a macro was not expanded" }));
                continue;
            }
            let name = test_name(case.check);
            units.push(json!({ "name": name, "kind": "test", "role": "test",
                "files": [{ "file": file, "first_line": 1, "last_line": 3 }] }));
            let mut own = Vec::new();
            for spec in &case.references {
                own.push(json!({ "to": name_of(spec), "member": "Run" }));
                references.push(json!({ "from": name, "to": name_of(spec), "member": "Run", "file": file, "line": 2 }));
            }
            for address in &case.needs {
                needs.push(json!({ "unit": name, "kind": "route", "address": address, "file": file, "line": 2 }));
            }
            let mut unread_of_test = Vec::new();
            if case.unread {
                unread_of_test.push(json!({ "file": file, "line": 2 }));
                unread.push(json!({ "unit": name, "file": file, "line": 2, "reason": "the route is built" }));
            }
            tests.push(json!({ "unit": name, "file": file, "first_line": 1, "last_line": 3,
                "references": own, "needs": case.needs, "unread": unread_of_test }));
        }
        graph_document(json!({
            "units": units,
            "references": references,
            "needs": needs,
            "offers": offers,
            "tests": tests,
            "unread": unread,
            "unclaimed": area.unclaimed,
            "unreadable": unreadable,
        }))
    }

    /// The repository, committed, with every file and every graph. No Check has run.
    fn repository(&self) -> Repo {
        let repo = Repo::in_new_folder("payouts", "main");
        let mut project = format!(
            "cli = \"{}\"\n\n[[repository]]\nname = \"payouts\"\ntarget = \"main\"\n",
            cli_version()
        );
        if let Some(name) = self.other_repository {
            project.push_str(&format!("\n[[repository]]\nname = \"{name}\"\ntarget = \"main\"\n"));
        }
        for (name, areas) in &self.components {
            project.push_str(&format!(
                "\n[[component]]\nname = \"{name}\"\nareas = [{}]\n",
                list(areas)
            ));
        }
        project.push_str("\n[[area]]\nname = \"model\"\nrepository = \"payouts\"\n");
        let mut repository = "model_repository = \"payouts\"\nname = \"payouts\"\n\n[[area]]\nname = \"model\"\nmounts = [\"azimuth\"]\n".to_string();
        for area in &self.areas {
            project.push_str(&format!(
                "\n[[area]]\nname = \"{}\"\nrepository = \"{}\"\n",
                area.name, area.repository
            ));
            if area.repository != "payouts" {
                continue;
            }
            repository.push_str(&format!(
                "\n[[area]]\nname = \"{0}\"\nmounts = [\"{0}\"]\n",
                area.name
            ));
            for spec in &area.units {
                repo.write(&file_of(area.name, spec), UNIT_TEXT);
            }
            for file in &area.loose {
                repo.write(&format!("{}/{file}", area.name), UNIT_TEXT);
            }
            for file in area.unclaimed.iter().chain(&area.unreadable) {
                if !repo.path(file).exists() {
                    repo.write(file, UNIT_TEXT);
                }
            }
            if !area.profile {
                continue;
            }
            repository.push_str(&format!("profile = \"azimuth/structure/{}.toml\"\n", area.name));
            let graph = repo.beside(&format!("{}.json", area.name));
            let mut arguments = format!("--document {}", graph.display());
            for spec in &area.later {
                let added = repo.beside(&format!("{}-{}.json", area.name, name_of(spec)));
                repo.write_graph(
                    &format!("{}-{}.json", area.name, name_of(spec)),
                    &json!({ "units": [unit(area.name, spec)] }),
                );
                arguments.push_str(&format!(
                    " --add {} {}",
                    file_of(area.name, spec),
                    added.display()
                ));
            }
            if area.fails {
                arguments.push_str(" --fail broken");
            }
            let managed = area
                .managed
                .as_ref()
                .map(|folders| format!("managed = [{}]\n\n", list(folders)))
                .unwrap_or_default();
            let mut kinds: String = KINDS
                .iter()
                .map(|(kind, folder, role)| {
                    format!("\n[[kind]]\nname = \"{kind}\"\nrole = \"{role}\"\nmatch = {{ path = \"**/{folder}/{{Name}}.txt\" }}\nunit_name = \"{{Name}}\"\n")
                })
                .collect();
            if area.schema {
                kinds.push_str(MIGRATION_KIND);
            }
            repo.write(
                &format!("azimuth/structure/{}.toml", area.name),
                &format!(
                    "{managed}{}{kinds}{}",
                    graph_builder_table(&arguments),
                    area.further
                ),
            );
            repo.write_graph(&format!("{}.json", area.name), &self.document(area));
        }
        for suite in &self.suites {
            project.push_str(&format!(
                "\n[[suite]]\nname = \"{}\"\narea = \"{}\"\npath = \"{}\"\nadapter = \"text-suite-adapter\"\nmarker = \"# Check: <id>\"\nneeds = []\nstarts = [{}]\nloads = [{}]\n",
                suite.name,
                suite.area,
                suite.path,
                list(&suite.starts),
                list(&suite.loads)
            ));
        }
        let mut intent = "# Payouts\n\nMoney that a seller is owed.\n\n### Requirement: payouts-are-handled\nThe product handles a payout.\nReason: a seller waits for the money.\n".to_string();
        let mut verification = "### Requirement: payouts-are-handled\n".to_string();
        for case in &self.cases {
            let check = case.check;
            repo.write(
                &self.test_file(case),
                &format!("test: {}\n# Check: {check}\noutcome: passed\n", test_name(check)),
            );
            intent.push_str(&format!("\n#### Scenario: {check}\nA payout is asked for.\nThe product answers.\n"));
            verification.push_str(&format!(
                "#### Scenario: {check}\n- Check: {check}\n  Suite: {}\n  The product answers for {check}.\n\n",
                case.suite
            ));
        }
        repo.write("azimuth/capabilities/payouts/intent.md", &intent);
        repo.write("azimuth/capabilities/payouts/verification.md", &verification);
        repo.write(PROJECT_FILE, &project);
        repo.write(REPOSITORY_FILE, &repository);
        repo.write(".azimuth/.gitignore", "*\n");
        repo.commit_all("the payouts product");
        repo
    }

    /// The repository with a verified pass for every Check.
    fn kept(&self) -> Repo {
        let repo = self.repository();
        repo.run_json(&[], 0);
        repo
    }
}

fn edit(repo: &Repo, file: &str) {
    repo.replace(file, "second line", "another second line");
}

// What the core says of an owed Check

fn sorted(items: &Value) -> Vec<Value> {
    let mut items = items.as_array().cloned().unwrap_or_default();
    items.sort_by_key(Value::to_string);
    items
}

/// The entries of `owed_by`, by reason, with sorted files and units. Fails when there is none.
fn entries_of(check: &Value) -> Value {
    let listed = check["owed_by"]
        .as_array()
        .unwrap_or_else(|| panic!("no `owed_by` list: {check:#}"));
    let mut entries: Vec<Value> = listed
        .iter()
        .map(|entry| {
            let mut entry = entry.clone();
            for key in ["files", "units"] {
                assert!(entry[key].is_array(), "no `{key}` list: {check:#}");
                entry[key] = sorted(&entry[key]).into();
            }
            entry
        })
        .collect();
    entries.sort_by_key(|entry| entry["reason"].to_string());
    entries.into()
}

fn owed_by(repo: &Repo, check: &str) -> Value {
    entries_of(&repo.check_show(check))
}

fn reasons(repo: &Repo, check: &str) -> Vec<String> {
    owed_by(repo, check)
        .as_array()
        .expect("the entries")
        .iter()
        .map(|entry| entry["reason"].as_str().expect("a reason").to_string())
        .collect()
}

/// The reasons of a Check and the files of all its entries.
fn reasons_and_files(repo: &Repo, check: &str) -> (Vec<String>, Vec<String>) {
    let files = owed_by(repo, check)
        .as_array()
        .expect("the entries")
        .iter()
        .flat_map(|entry| strings_of(&entry["files"]))
        .collect();
    (reasons(repo, check), files)
}

fn entry(reason: &str, files: &[&str], units: &[(&str, &str)]) -> Value {
    let units: Vec<Value> = units
        .iter()
        .map(|(area, name)| json!({ "area": area, "name": name }))
        .collect();
    json!({ "reason": reason, "files": sorted(&json!(files)), "units": sorted(&units.into()) })
}

fn fallback(file: &str, units: &[(&str, &str)], would_owe: bool) -> Value {
    let mut fallback = entry("fallback", &[file], units);
    fallback["would_owe_if_managed"] = would_owe.into();
    fallback
}

fn show_text(repo: &Repo, check: &str) -> String {
    let output = repo.azimuth(&["check", "show", check]);
    output.expect_status(0);
    output.stdout.clone()
}

const SLICE: &str = "api/Payouts/ApprovePayout.txt";
const OTHER_SLICE: &str = "api/Payouts/RefundPayout.txt";
const POLICY: &str = "api/Policies/ApprovalPolicy.txt";
const APPROVAL_TEST: &str = "api/tests/approval_is_recorded.txt";

// The command and the document

// behavior-alpha-14-planning: `azimuth plan` is a wrong command and ends with status 2
#[test]
fn guard_there_is_no_plan_command() {
    let repo = payouts().kept();
    repo.azimuth(&["plan"]).expect_status(2);
}

// behavior-alpha-14-planning: `azimuth check show` prints why a Check is owed, beside the changed part and files
#[test]
fn check_show_prints_the_reason_beside_the_part_and_the_file() {
    let repo = payouts().kept();
    edit(&repo, POLICY);
    let text = show_text(&repo, APPROVAL);
    for wanted in ["reached", "helpers", POLICY] {
        assert!(text.contains(wanted), "no `{wanted}`:\n{text}");
    }
}

// behavior-alpha-14-planning: The `check-1` document of an owed Check holds `owed_by`, one entry for each reason, with `reason`, `files` and `units`
#[test]
fn check_1_holds_the_reason_with_its_files_and_units() {
    let repo = payouts().kept();
    edit(&repo, POLICY);
    edit(&repo, OTHER_SLICE);
    assert_eq!(owed_by(&repo, APPROVAL), json!([entry("reached", &[POLICY], &[("api", "ApprovalPolicy")])]));
}

// behavior-alpha-14-planning: The `check-1` document of an owed Check holds `owed_by`, one entry for each reason, with `reason`, `files` and `units`
#[test]
fn two_edits_of_one_reason_stand_in_one_entry() {
    let repo = payouts().kept();
    edit(&repo, SLICE);
    edit(&repo, POLICY);
    assert_eq!(
        owed_by(&repo, APPROVAL),
        json!([entry("reached", &[SLICE, POLICY], &[("api", "ApprovePayout"), ("api", "ApprovalPolicy")])])
    );
}

// behavior-alpha-14-planning: The `check-1` document of an owed Check holds `owed_by`, one entry for each reason, with `reason`, `files` and `units`
#[test]
fn guard_a_check_that_never_ran_holds_no_owed_by() {
    let repo = payouts().repository();
    let document = repo.check_show(APPROVAL);
    assert_eq!(document["owed_by"], Value::Null, "{document:#}");
}

// behavior-alpha-14-planning: A Check owed by two kinds of edit has two entries
#[test]
fn two_kinds_of_edit_give_two_entries() {
    let repo = payouts().kept();
    edit(&repo, POLICY);
    repo.append(APPROVAL_TEST, "one more line\n");
    assert_eq!(
        owed_by(&repo, APPROVAL),
        json!([
            entry("reached", &[POLICY], &[("api", "ApprovalPolicy")]),
            entry("test", &[APPROVAL_TEST], &[("api", "approval_is_recorded")]),
        ])
    );
}

// behavior-alpha-14-planning: `reason` of an owed Check whose input changed stays `an input changed`, and the words of the table stand in `owed_by`
#[test]
fn the_reason_of_the_check_stays_and_owed_by_holds_the_word() {
    let repo = payouts().kept();
    edit(&repo, POLICY);
    let document = repo.check_show(APPROVAL);
    assert_eq!(
        (document["reason"].clone(), document["owed_by"][0]["reason"].clone()),
        (json!("an input changed"), json!("reached")),
        "{document:#}"
    );
}

// The reasons of a narrowed Check

/// `AuthMiddleware` is global code of `api` and uses `SessionList`.
fn with_middleware() -> World {
    let mut world = payouts();
    let api = world.area("api");
    api.units.extend(["root:AuthMiddleware", "shared:SessionList"]);
    api.references.push(("root:AuthMiddleware", "shared:SessionList"));
    world
}

const MIDDLEWARE: &str = "api/Root/AuthMiddleware.txt";

// behavior-alpha-14-planning: An edit of global code or of what it uses gives the reason `global`
#[test]
fn an_edit_of_global_code_gives_global() {
    let repo = with_middleware().kept();
    edit(&repo, MIDDLEWARE);
    assert_eq!(owed_by(&repo, APPROVAL), json!([entry("global", &[MIDDLEWARE], &[("api", "AuthMiddleware")])]));
}

// behavior-alpha-14-planning: An edit of global code or of what it uses gives the reason `global`
#[test]
fn an_edit_of_what_global_code_uses_gives_global() {
    let repo = with_middleware().kept();
    let sessions = "api/Shared/SessionList.txt";
    edit(&repo, sessions);
    assert_eq!(owed_by(&repo, APPROVAL), json!([entry("global", &[sessions], &[("api", "SessionList")])]));
}

// behavior-alpha-14-planning: An edit of code that the tests reach by a need or a reference gives `reached`
#[test]
fn an_edit_of_a_slice_behind_a_need_gives_reached() {
    let repo = payouts().kept();
    edit(&repo, OTHER_SLICE);
    assert_eq!(owed_by(&repo, REFUND), json!([entry("reached", &[OTHER_SLICE], &[("api", "RefundPayout")])]));
}

// behavior-alpha-14-planning: An edit of code that the tests reach by a need or a reference gives `reached`
#[test]
fn an_edit_of_a_referenced_unit_gives_reached() {
    let repo = payouts().kept();
    edit(&repo, "worker/Payouts/SendPayouts.txt");
    assert_eq!(reasons(&repo, SENDING), ["reached"]);
}

// behavior-alpha-14-planning: An edit of the Check's test or of apparatus that it reaches gives `test`
#[test]
fn an_edit_of_the_test_gives_test() {
    let repo = payouts().kept();
    repo.append(APPROVAL_TEST, "one more line\n");
    assert_eq!(
        owed_by(&repo, APPROVAL),
        json!([entry("test", &[APPROVAL_TEST], &[("api", "approval_is_recorded")])])
    );
}

// behavior-alpha-14-planning: An edit of the Check's test or of apparatus that it reaches gives `test`
#[test]
fn an_edit_of_reached_apparatus_gives_test() {
    let mut world = payouts();
    world.area("api").units.push("harness:PayoutHarness");
    world.case(APPROVAL).references = vec!["harness:PayoutHarness"];
    let repo = world.kept();
    let harness = "api/harness/PayoutHarness.txt";
    edit(&repo, harness);
    assert_eq!(owed_by(&repo, APPROVAL), json!([entry("test", &[harness], &[("api", "PayoutHarness")])]));
}

const MIGRATION: &str = "api/Migrations/0002.txt";

/// The area `api` with a kind of migrations, one migration and another that the builder reports
/// once its file is written.
fn with_migrations() -> World {
    let mut world = payouts();
    let api = world.area("api");
    api.schema = true;
    api.units.push("migration:0001");
    api.later.push("migration:0002");
    world
}

// behavior-alpha-14-planning: A new migration gives `schema`, and the text names it
#[test]
fn a_new_migration_gives_schema() {
    let repo = with_migrations().kept();
    repo.write(MIGRATION, UNIT_TEXT);
    assert_eq!(owed_by(&repo, APPROVAL), json!([entry("schema", &[MIGRATION], &[("api", "0002")])]));
}

// behavior-alpha-14-planning: A new migration gives `schema`, and the text names it
#[test]
fn the_text_says_schema_and_names_the_new_migration() {
    let repo = with_migrations().kept();
    repo.write(MIGRATION, UNIT_TEXT);
    let text = show_text(&repo, APPROVAL);
    for wanted in ["schema", MIGRATION] {
        assert!(text.contains(wanted), "no `{wanted}`:\n{text}");
    }
}

// behavior-alpha-14-planning: An edit of a unit that joins through a setup gives `setup`
#[test]
fn an_edit_of_a_setup_gives_setup() {
    let mut world = payouts();
    let api = world.area("api");
    api.units.extend(["shared:PayoutService", "setup:PayoutsSetup"]);
    api.references.extend([
        ("slice:ApprovePayout", "shared:PayoutService"),
        ("setup:PayoutsSetup", "shared:PayoutService"),
    ]);
    let repo = world.kept();
    let setup = "api/setup/PayoutsSetup.txt";
    edit(&repo, setup);
    assert_eq!(owed_by(&repo, APPROVAL), json!([entry("setup", &[setup], &[("api", "PayoutsSetup")])]));
}

// The global fallback

// behavior-alpha-14-planning: An edit of a file in no unit gives `fallback`
#[test]
fn a_file_in_no_unit_gives_fallback() {
    let mut world = payouts();
    world.area("api").loose.push("Mail/approval.txt");
    let repo = world.kept();
    let mail = "api/Mail/approval.txt";
    edit(&repo, mail);
    assert_eq!(owed_by(&repo, APPROVAL), json!([fallback(mail, &[], true)]));
}

/// The folder `Legacy` of `api` is not managed, and holds the slice `GrantApproval`, which no test
/// reaches, and `Approvals`, which `ApprovePayout` references.
fn with_legacy() -> World {
    let mut world = payouts();
    let api = world.area("api");
    api.managed = Some(vec!["api/Payouts", "api/Policies", "api/Shared", "api/tests"]);
    api.units.extend(["legacy:GrantApproval", "legacy:Approvals"]);
    api.references.push(("slice:ApprovePayout", "legacy:Approvals"));
    world
}

const UNREACHED_LEGACY: &str = "api/Legacy/GrantApproval.txt";
const REACHED_LEGACY: &str = "api/Legacy/Approvals.txt";

// behavior-alpha-14-planning: An edit of a unit of a code role outside the managed folders gives `fallback`
#[test]
fn a_unit_outside_the_managed_folders_gives_fallback() {
    let repo = with_legacy().kept();
    edit(&repo, REACHED_LEGACY);
    assert_eq!(reasons_and_files(&repo, APPROVAL), (vec!["fallback".to_string()], vec![REACHED_LEGACY.to_string()]));
}

// behavior-alpha-14-planning: `azimuth check show` of a Check owed by an edit of a unit of a code role outside the managed folders says what it would owe if managed
#[test]
fn check_show_says_what_it_would_owe_if_managed() {
    let repo = with_legacy().kept();
    edit(&repo, REACHED_LEGACY);
    let text = show_text(&repo, APPROVAL);
    assert!(text.contains("would owe if managed"), "{text}");
}

// behavior-alpha-14-planning: Its `fallback` entry holds `would_owe_if_managed` `true` when the Check reaches the unit
#[test]
fn a_check_that_reaches_the_unit_would_owe_if_managed() {
    let repo = with_legacy().kept();
    edit(&repo, REACHED_LEGACY);
    assert_eq!(owed_by(&repo, APPROVAL), json!([fallback(REACHED_LEGACY, &[("api", "Approvals")], true)]));
}

// behavior-alpha-14-planning: Its `fallback` entry holds `would_owe_if_managed` `true` when the Check reaches the unit
#[test]
fn the_floor_check_would_owe_an_unreached_unit_if_managed() {
    let repo = with_legacy().kept();
    edit(&repo, UNREACHED_LEGACY);
    assert_eq!(owed_by(&repo, API_FLOOR), json!([fallback(UNREACHED_LEGACY, &[("api", "GrantApproval")], true)]));
}

// behavior-alpha-14-planning: It holds `false` when the Check would be kept with the unit in a managed folder
#[test]
fn a_check_that_would_be_kept_holds_false() {
    let repo = with_legacy().kept();
    edit(&repo, UNREACHED_LEGACY);
    assert_eq!(owed_by(&repo, APPROVAL), json!([fallback(UNREACHED_LEGACY, &[("api", "GrantApproval")], false)]));
}

// behavior-alpha-14-planning: `azimuth status --json` holds "would owe if managed" for such a Check too
#[test]
fn status_holds_would_owe_if_managed() {
    let repo = with_legacy().kept();
    edit(&repo, REACHED_LEGACY);
    let status = repo.status_json();
    let checks = status_checks(&status);
    assert_eq!(
        [APPROVAL, REFUND].map(|check| checks[check]["owed_by"][0]["would_owe_if_managed"].clone()),
        [json!(true), json!(false)],
        "{status:#}"
    );
}

// behavior-alpha-14-planning: `owed_by` holds no entry whose reason is "would owe if managed"
#[test]
fn would_owe_if_managed_is_no_entry_of_its_own() {
    let repo = with_legacy().kept();
    edit(&repo, REACHED_LEGACY);
    assert_eq!(reasons(&repo, APPROVAL), ["fallback"]);
}

// The floor, loaded files and files read by path

// behavior-alpha-14-planning: The floor Check after an edit that owes no other Check gives `floor`
#[test]
fn an_edit_that_owes_no_other_check_gives_floor() {
    let mut world = payouts();
    world.area("api").units.push("shared:PayoutExport");
    let repo = world.kept();
    let export = "api/Shared/PayoutExport.txt";
    edit(&repo, export);
    assert_eq!(owed_by(&repo, API_FLOOR), json!([entry("floor", &[export], &[("api", "PayoutExport")])]));
}

// behavior-alpha-14-planning: An edit of a file under `loads` gives `loaded`
#[test]
fn a_loaded_file_gives_loaded() {
    let stand_in = "api/stand-ins/bank.json";
    let mut world = payouts();
    world.area("api").loose.push("stand-ins/bank.json");
    world.suite("api-tests").loads.push(stand_in);
    let repo = world.kept();
    edit(&repo, stand_in);
    assert_eq!(owed_by(&repo, APPROVAL), json!([entry("loaded", &[stand_in], &[])]));
}

// behavior-alpha-14-planning: An edit of a file of a `[[reads]]` pattern whose reader the Check reaches gives `read by`
#[test]
fn a_file_read_by_a_reached_unit_gives_read_by() {
    let mut world = payouts();
    let api = world.area("api");
    api.units.push("policy:TemplateReader");
    api.references.push(("slice:ApprovePayout", "policy:TemplateReader"));
    api.loose.push("templates/payouts.csv");
    api.further = "\n[[reads]]\nfiles = \"api/templates/**\"\nby = \"TemplateReader\"\n".to_string();
    let repo = world.kept();
    let template = "api/templates/payouts.csv";
    edit(&repo, template);
    assert_eq!(reasons_and_files(&repo, APPROVAL), (vec!["read by".to_string()], vec![template.to_string()]));
}

// Checks that are not narrowed

/// The reasons and files of a Check after an edit of the slice of the refund, which the tests of
/// the approval do not reach.
fn after_the_other_slice(world: World, check: &str) -> (Vec<String>, Vec<String>) {
    let repo = world.kept();
    edit(&repo, OTHER_SLICE);
    reasons_and_files(&repo, check)
}

fn only(reason: &str) -> (Vec<String>, Vec<String>) {
    (vec![reason.to_string()], vec![OTHER_SLICE.to_string()])
}

// behavior-alpha-14-planning: An edit while a test has a route that the builder could not read gives `unnarrowed, unread route`
#[test]
fn an_unread_route_gives_unnarrowed_unread_route() {
    let mut world = payouts();
    world.case(APPROVAL).unread = true;
    assert_eq!(after_the_other_slice(world, APPROVAL), only("unnarrowed, unread route"));
}

// behavior-alpha-14-planning: An edit while a test needs a route that no unit offers gives `unnarrowed, no offer`
#[test]
fn a_need_with_no_offer_gives_unnarrowed_no_offer() {
    let mut world = payouts();
    world.case(APPROVAL).needs.push("api: GET /api/payouts/{id}/history");
    assert_eq!(after_the_other_slice(world, APPROVAL), only("unnarrowed, no offer"));
}

// behavior-alpha-14-planning: An edit while the builder failed gives `unnarrowed, builder failed`
#[test]
fn a_failed_builder_gives_unnarrowed_builder_failed() {
    let mut world = payouts();
    world.area("api").fails = true;
    assert_eq!(after_the_other_slice(world, APPROVAL), only("unnarrowed, builder failed"));
}

// behavior-alpha-14-planning: When the builder of the area that holds a suite fails, an edit gives its Checks `unnarrowed, builder failed`
#[test]
fn every_check_of_a_suite_in_a_failed_area_takes_builder_failed() {
    let mut world = payouts();
    world.area("api").fails = true;
    let repo = world.kept();
    edit(&repo, OTHER_SLICE);
    assert_eq!(
        [API_FLOOR, APPROVAL, REFUND].map(|check| reasons(&repo, check)),
        [["unnarrowed, builder failed"]; 3]
    );
}

/// `api-tests` starts `worker` beside `api`, its tests need no address of `worker`, and the builder
/// of `worker` fails.
fn with_a_failed_worker() -> World {
    let mut world = payouts();
    world.suite("api-tests").starts = vec!["api", "worker"];
    world.area("worker").fails = true;
    world
}

const WORKER_SLICE: &str = "worker/Payouts/SendPayouts.txt";

/// The reasons and files of each Check of `api-tests` after one edit.
fn of_the_api_suite(world: World, file: &str) -> [(Vec<String>, Vec<String>); 3] {
    let repo = world.kept();
    edit(&repo, file);
    [API_FLOOR, APPROVAL, REFUND].map(|check| reasons_and_files(&repo, check))
}

fn fallback_alone(file: &str) -> [(Vec<String>, Vec<String>); 3] {
    std::array::from_fn(|_| (vec!["fallback".to_string()], vec![file.to_string()]))
}

// behavior-alpha-14-planning: When the builder of another area that a suite uses fails, an edit of a file of that area gives the suite's Checks `fallback`, not `unnarrowed, builder failed`
#[test]
fn a_failed_builder_of_another_component_gives_fallback() {
    assert_eq!(of_the_api_suite(with_a_failed_worker(), WORKER_SLICE), fallback_alone(WORKER_SLICE));
}

// behavior-alpha-14-planning: When the builder of another area that a suite uses fails, an edit of a file of that area gives the suite's Checks `fallback`, not `unnarrowed, builder failed`
#[test]
fn a_failed_builder_of_a_library_gives_fallback() {
    let mut world = with_domain();
    world.area("domain").fails = true;
    assert_eq!(of_the_api_suite(world, HOLIDAYS), fallback_alone(HOLIDAYS));
}

// behavior-alpha-14-planning: When the builder of another area that a suite uses fails, an edit of a file of that area gives the suite's Checks `fallback`, not `unnarrowed, builder failed`
#[test]
fn a_referenced_file_of_a_failed_library_gives_fallback() {
    let mut world = with_domain();
    world.area("domain").fails = true;
    let money = "domain/Shared/Money.txt";
    // The refund references the file, which no graph covers, so it is also an edit of its own unit.
    // `entries_of` sorts the entries by reason.
    let [floor, approval, _] = fallback_alone(money);
    let refund = (vec!["fallback".to_string(), "reached".to_string()], vec![money.to_string(); 2]);
    assert_eq!(of_the_api_suite(world, money), [floor, approval, refund]);
}

// behavior-alpha-14-planning: When the builder of another area that a suite uses fails, an edit of a file of that area gives the suite's Checks `fallback`, not `unnarrowed, builder failed`
#[test]
fn guard_a_failed_builder_of_another_area_leaves_the_check_narrowed() {
    let repo = with_a_failed_worker().kept();
    edit(&repo, OTHER_SLICE);
    let document = repo.check_show(APPROVAL);
    assert_eq!(
        (document["state"].clone(), document["owed_by"].as_array().is_none_or(Vec::is_empty)),
        (json!("kept"), true),
        "{document:#}"
    );
}

// behavior-alpha-14-planning: When the builder of another area that a suite uses fails, an edit of a file of that area gives the suite's Checks `fallback`, not `unnarrowed, builder failed`
#[test]
fn guard_a_need_on_the_failed_component_gives_builder_failed() {
    let mut world = with_a_failed_worker();
    world.case(APPROVAL).needs.push("worker: GET /status");
    let repo = world.kept();
    edit(&repo, WORKER_SLICE);
    assert_eq!(
        reasons_and_files(&repo, APPROVAL),
        (vec!["unnarrowed, builder failed".to_string()], vec![WORKER_SLICE.to_string()])
    );
}

// behavior-alpha-14-planning: An edit while a marker of the Check enrolls no test that the graph holds gives `unnarrowed, unread test`
#[test]
fn a_marker_with_no_test_gives_unnarrowed_unread_test() {
    let mut world = payouts();
    let mut export = case("export-is-recorded", "api-tests");
    export.unreadable = true;
    world.cases.push(export);
    assert_eq!(after_the_other_slice(world, "export-is-recorded"), only("unnarrowed, unread test"));
}

// behavior-alpha-14-planning: An edit in the repository of a suite that no graph builder reads gives `no builder reads this suite`
#[test]
fn a_suite_that_no_builder_reads_gives_that_reason() {
    let mut world = payouts();
    world.areas.push(plain_area("cli"));
    world.components.push(("payouts-cli", vec!["cli"]));
    world.suites.push(suite("cli-tests", "cli", &["payouts-cli"]));
    world.cases.push(case("payouts-are-listed", "cli-tests"));
    assert_eq!(after_the_other_slice(world, "payouts-are-listed"), only("no builder reads this suite"));
}

// What status carries

/// The `owed_by` of each owed Check in `status`, sorted as `owed_by` sorts, and of each owed Check
/// in `check show`.
fn carried(repo: &Repo) -> (BTreeMap<String, Value>, BTreeMap<String, Value>) {
    let status = repo.status_json();
    let owed: BTreeMap<String, Value> = status_checks(&status)
        .into_iter()
        .filter(|(_, check)| check["state"] == "owed")
        .collect();
    assert!(!owed.is_empty(), "no Check is owed: {status:#}");
    let shown = owed.keys().map(|check| (check.clone(), owed_by(repo, check))).collect();
    let listed = owed.into_iter().map(|(id, check)| (id, entries_of(&check))).collect();
    (listed, shown)
}

// behavior-alpha-14-planning: `azimuth status --json` carries the same for every owed Check
#[test]
fn status_carries_what_check_show_prints_for_every_owed_check() {
    let repo = with_middleware().kept();
    edit(&repo, MIDDLEWARE);
    edit(&repo, OTHER_SLICE);
    let (listed, shown) = carried(&repo);
    assert_eq!(listed, shown);
}

// behavior-alpha-14-planning: Each owed Check of `status-2` holds `owed_by`
#[test]
fn every_owed_check_of_status_holds_owed_by_and_no_kept_one() {
    let repo = payouts().kept();
    edit(&repo, OTHER_SLICE);
    let status = repo.status_json();
    let checks = status_checks(&status);
    let holding: BTreeMap<&String, bool> = checks
        .iter()
        .map(|(id, check)| (id, check["owed_by"].as_array().is_some_and(|held| !held.is_empty())))
        .collect();
    let owed: BTreeMap<&String, bool> = checks.iter().map(|(id, check)| (id, check["state"] == "owed")).collect();
    assert!(owed.values().any(|owed| *owed), "no Check is owed: {status:#}");
    assert_eq!(holding, owed, "{status:#}");
}

// behavior-alpha-14-planning: Each owed Check of `status-2` holds `owed_by`
#[test]
fn requirement_show_holds_the_same_entries() {
    let repo = payouts().kept();
    edit(&repo, POLICY);
    let output = repo.azimuth(&["requirement", "show", "payouts-are-handled", "--json"]);
    output.expect_status(0);
    let document = output.json();
    assert_eq!(
        entries_of(&status_checks(&document)[APPROVAL]),
        json!([entry("reached", &[POLICY], &[("api", "ApprovalPolicy")])])
    );
}

// Library areas

const CLOCK: &str = "domain/Root/PayoutClock.txt";
const HOLIDAYS: &str = "domain/holidays.json";
const LIBRARY_MIGRATION: &str = "data/Migrations/0001.txt";

/// The library area `domain`, which `api` and `worker` reach and `website` does not. Its global
/// unit `PayoutClock` is referenced by no code.
fn with_domain() -> World {
    let mut world = payouts();
    let mut domain = area("domain");
    domain.units = vec!["shared:Money", "root:PayoutClock"];
    domain.loose.push("holidays.json");
    world.areas.push(domain);
    for (from_area, from) in [("api", "slice:RefundPayout"), ("worker", "slice:SendPayouts")] {
        world.area(from_area).across.push((from, "domain", "shared:Money"));
    }
    world
}

/// The entries of a Check of `api-tests` and of one of `worker-tests` after one edit.
fn of_both_suites(world: World, file: &str) -> [Value; 2] {
    let repo = world.kept();
    edit(&repo, file);
    [APPROVAL, SENDING].map(|check| owed_by(&repo, check))
}

// behavior-alpha-14-planning: An edit of a file in no unit of a library area gives `fallback` for the Checks of a suite that starts a component that reaches it
#[test]
fn a_file_in_no_unit_of_a_library_gives_fallback() {
    let wanted = json!([fallback(HOLIDAYS, &[], true)]);
    assert_eq!(of_both_suites(with_domain(), HOLIDAYS), [wanted.clone(), wanted]);
}

// behavior-alpha-14-planning: An edit of a global unit of a library area gives `global` for those Checks
#[test]
fn a_global_unit_of_a_library_gives_global() {
    let wanted = json!([entry("global", &[CLOCK], &[("domain", "PayoutClock")])]);
    assert_eq!(of_both_suites(with_domain(), CLOCK), [wanted.clone(), wanted]);
}

// behavior-alpha-14-planning: An edit of a schema unit of a library area gives `schema` for those Checks
#[test]
fn a_schema_unit_of_a_library_gives_schema() {
    let mut world = payouts();
    let mut data = area("data");
    data.schema = true;
    data.units = vec!["shared:PayoutsDbContext", "migration:0001"];
    world.areas.push(data);
    for (from_area, from) in [("api", "slice:RefundPayout"), ("worker", "slice:SendPayouts")] {
        world.area(from_area).across.push((from, "data", "shared:PayoutsDbContext"));
    }
    let wanted = json!([entry("schema", &[LIBRARY_MIGRATION], &[("data", "0001")])]);
    assert_eq!(of_both_suites(world, LIBRARY_MIGRATION), [wanted.clone(), wanted]);
}

// Tests and apparatus outside the managed folders

/// Only the slices and the policies of `api` are managed, so its tests and its harness are not.
fn with_unmanaged_tests() -> World {
    let mut world = payouts();
    world.area("api").managed = Some(vec!["api/Payouts", "api/Policies"]);
    world
}

const HARNESS: &str = "api/harness/PayoutHarness.txt";
const UNUSED_BUILDER: &str = "api/harness/PayoutBuilder.txt";

/// The test of the approval references `PayoutHarness`, which is outside the managed folders.
fn with_unmanaged_harness() -> World {
    let mut world = with_unmanaged_tests();
    world.area("api").units.push("harness:PayoutHarness");
    world.case(APPROVAL).references = vec!["harness:PayoutHarness"];
    world
}

// behavior-alpha-14-planning: An edit of a test outside the managed folders gives `test`, and owes only the Checks whose markers it carries
#[test]
fn an_edit_of_a_test_outside_the_managed_folders_gives_test() {
    let repo = with_unmanaged_tests().kept();
    repo.append(APPROVAL_TEST, "one more line\n");
    assert_eq!(
        owed_by(&repo, APPROVAL),
        json!([entry("test", &[APPROVAL_TEST], &[("api", "approval_is_recorded")])])
    );
    assert_eq!([API_FLOOR, REFUND].map(|check| state_of(&repo, check)), ["kept", "kept"]);
}

// behavior-alpha-14-planning: An edit of apparatus outside the managed folders that a test reaches gives `test`, and owes only the Checks whose tests reach it
#[test]
fn an_edit_of_reached_apparatus_outside_the_managed_folders_gives_test() {
    let repo = with_unmanaged_harness().kept();
    edit(&repo, HARNESS);
    assert_eq!(owed_by(&repo, APPROVAL), json!([entry("test", &[HARNESS], &[("api", "PayoutHarness")])]));
    assert_eq!([API_FLOOR, REFUND].map(|check| state_of(&repo, check)), ["kept", "kept"]);
}

// behavior-alpha-14-planning: An edit of apparatus outside the managed folders that a test reaches changes the `tests` part of the Checks whose tests reach it
#[test]
fn reached_apparatus_outside_the_managed_folders_changes_the_tests_part() {
    let repo = with_unmanaged_harness().kept();
    edit(&repo, HARNESS);
    assert_eq!(parts_changed_set(&repo.check_show(APPROVAL)), set_of(&["tests"]));
}

// behavior-alpha-14-planning: An edit of apparatus outside the managed folders that nothing reaches and no suite loads gives `fallback`, and owes every Check of the suites that use its area
#[test]
fn unreached_apparatus_outside_the_managed_folders_gives_fallback() {
    let mut world = with_unmanaged_tests();
    world.area("api").units.push("harness:PayoutBuilder");
    assert_eq!(of_the_api_suite(world, UNUSED_BUILDER), fallback_alone(UNUSED_BUILDER));
}

// behavior-alpha-14-planning: An edit of apparatus in a managed folder that nothing reaches and no suite loads owes only the floor Check
#[test]
fn unreached_apparatus_in_a_managed_folder_owes_only_the_floor() {
    let mut world = payouts();
    world.area("api").units.push("harness:PayoutBuilder");
    let repo = world.kept();
    edit(&repo, UNUSED_BUILDER);
    assert_eq!(
        [API_FLOOR, APPROVAL, REFUND].map(|check| state_of(&repo, check)),
        ["owed", "kept", "kept"]
    );
    assert_eq!(reasons(&repo, API_FLOOR), ["floor"]);
}

// behavior-alpha-14-planning: A file of a `[[reads]]` pattern whose reader is apparatus outside the managed folders that a test reaches owes only the Checks whose tests reach the reader, not every Check of its area
#[test]
fn a_file_read_by_reached_apparatus_outside_the_managed_folders_owes_only_its_checks() {
    let mut world = with_unmanaged_harness();
    let api = world.area("api");
    api.loose.push("templates/payouts.csv");
    api.further = "\n[[reads]]\nfiles = \"api/templates/**\"\nby = \"PayoutHarness\"\n".to_string();
    let repo = world.kept();
    edit(&repo, "api/templates/payouts.csv");
    assert_eq!(
        [API_FLOOR, APPROVAL, REFUND].map(|check| state_of(&repo, check)),
        ["kept", "owed", "kept"]
    );
}

// behavior-alpha-14-planning: An edit of a unit of a code role outside the managed folders gives `fallback`
#[test]
fn guard_a_unit_of_a_code_role_beside_unmanaged_tests_gives_fallback() {
    let mut world = with_unmanaged_tests();
    world.area("api").units.push("shared:PayoutExport");
    let export = "api/Shared/PayoutExport.txt";
    assert_eq!(of_the_api_suite(world, export), fallback_alone(export));
}

// Deleted files

/// The repository with a verified pass for every Check, run while `file`, which holds a unit that
/// the builder reports only while the file is there, was in the tree. Then the file is deleted.
fn after_deleting(world: World, file: &str) -> Repo {
    let repo = world.repository();
    repo.write(file, UNIT_TEXT);
    repo.commit_all("a unit that is deleted later");
    repo.run_json(&[], 0);
    repo.remove(file);
    repo
}

// behavior-alpha-14-planning: The entry of a deleted file gives `fallback` and holds `would_owe_if_managed` `true`
#[test]
fn a_deleted_file_gives_fallback_that_would_be_owed_if_managed() {
    let mut world = with_legacy();
    world.area("api").later.push("legacy:RevokeApproval");
    let revoke = "api/Legacy/RevokeApproval.txt";
    let repo = after_deleting(world, revoke);
    let wanted = json!([fallback(revoke, &[], true)]);
    assert_eq!(
        [API_FLOOR, APPROVAL, REFUND].map(|check| owed_by(&repo, check)),
        [wanted.clone(), wanted.clone(), wanted]
    );
}

// behavior-alpha-14-planning: A deleted file owes only the Checks whose last result held it, and a Check whose tests never reached it stays kept
#[test]
fn a_check_that_never_reached_a_deleted_slice_stays_kept() {
    let mut world = payouts();
    let repo = world.kept();
    repo.remove(OTHER_SLICE);
    let api = world.area("api");
    api.units.retain(|unit| *unit != "slice:RefundPayout");
    api.offers.retain(|(unit, _)| *unit != "slice:RefundPayout");
    repo.write_graph("api.json", &world.document(&world.areas[0]));
    assert_eq!(state_of(&repo, APPROVAL), "kept");
}

// behavior-alpha-14-planning: A deleted file owes only the Checks whose last result held it, and a Check whose tests never reached it stays kept
#[test]
fn a_deleted_unit_that_only_the_floor_held_owes_only_the_floor_check() {
    let mut world = payouts();
    world.area("api").later.push("shared:PayoutExport");
    let export = "api/Shared/PayoutExport.txt";
    let repo = after_deleting(world, export);
    assert_eq!(owed_by(&repo, API_FLOOR), json!([fallback(export, &[], true)]));
    assert_eq!([APPROVAL, REFUND].map(|check| state_of(&repo, check)), ["kept", "kept"]);
}

// behavior-alpha-14-planning: A deleted migration gives `fallback`, not `schema`
#[test]
fn a_deleted_migration_gives_fallback_and_not_schema() {
    let repo = after_deleting(with_migrations(), MIGRATION);
    assert_eq!(owed_by(&repo, APPROVAL), json!([fallback(MIGRATION, &[], true)]));
}

fn state_of(repo: &Repo, check: &str) -> String {
    repo.check_show(check)["state"].as_str().unwrap_or_default().to_string()
}
