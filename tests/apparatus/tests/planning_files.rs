//! Step 27 of docs/increments/alpha-14-planning.md, the half on files, `loads`, `[[reads]]`, the
//! global fallback, unnarrowed Checks, the schema and library areas. The builder is
//! `test-graph-builder`, which prints the document a test wrote.
//!
//! Each test keeps every Check by one run, changes one file and reads the state of Checks from
//! `azimuth status`. Every suite has a Check whose id sorts first and whose test reaches nothing, so
//! that the floor of the suite lands on it and never on the Check a test reads as kept.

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
const KINDS: [(&str, &str, &str); 8] = [
    ("slice", "Payouts", "operation"),
    ("policy", "Policies", "private"),
    ("shared", "Shared", "shared"),
    ("root", "Root", "global"),
    ("test", "tests", "test"),
    ("harness", "harness", "apparatus"),
    ("sample", "Samples", "other"),
    ("legacy", "Legacy", "shared"),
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
    managed: Option<String>,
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
        managed: Some(name.to_string()),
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
                .map(|folder| format!("managed = [\"{folder}\"]\n\n"))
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

fn state(repo: &Repo, check: &str) -> String {
    let status = repo.status_json();
    status_checks(&status)
        .get(check)
        .unwrap_or_else(|| panic!("status does not list {check}:\n{status:#}"))["state"]
        .as_str()
        .expect("a state")
        .to_string()
}

/// The state of each of these Checks, from one `status`.
fn states(repo: &Repo, checks: &[&str]) -> BTreeMap<String, String> {
    let status = repo.status_json();
    let listed = status_checks(&status);
    checks
        .iter()
        .map(|check| {
            let entry = listed
                .get(*check)
                .unwrap_or_else(|| panic!("status does not list {check}:\n{status:#}"));
            (check.to_string(), entry["state"].as_str().expect("a state").to_string())
        })
        .collect()
}

fn expected(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
    entries
        .iter()
        .map(|(check, state)| (check.to_string(), state.to_string()))
        .collect()
}

fn owed(checks: &[&str]) -> BTreeMap<String, String> {
    checks
        .iter()
        .map(|check| (check.to_string(), "owed".to_string()))
        .collect()
}

const API_CHECKS: [&str; 3] = [API_FLOOR, APPROVAL, REFUND];
const WORKER_CHECKS: [&str; 2] = [WORKER_FLOOR, SENDING];
const EVERY_CHECK: [&str; 7] = [
    API_FLOOR,
    APPROVAL,
    REFUND,
    WEBSITE_FLOOR,
    WEBSITE_PAGE,
    WORKER_FLOOR,
    SENDING,
];

// Files in no unit and areas

/// `api/Mail/approval.txt` is the text of an email and stands in no unit.
fn with_mail_text() -> World {
    let mut world = payouts();
    world.area("api").loose.push("Mail/approval.txt");
    world
}

// behavior-alpha-14-planning: An edit of a file that is in no unit, in an area of a component that a suite starts, owes every Check of the suite
#[test]
fn a_file_in_no_unit_owes_every_check_of_a_suite_that_starts_its_component() {
    let repo = with_mail_text().kept();
    edit(&repo, "api/Mail/approval.txt");
    assert_eq!(states(&repo, &API_CHECKS), owed(&API_CHECKS));
}

/// The suite `journey-tests` stands in the area `journeys`, which builds a component it does not
/// start.
fn with_journeys() -> World {
    let mut world = payouts();
    let mut journeys = area("journeys");
    journeys.loose.push("notes.txt");
    world.areas.push(journeys);
    world.components.push(("journeys", vec!["journeys"]));
    world.suites.push(suite("journey-tests", "journeys", &["api"]));
    let mut journey = case("journey-is-walked", "journey-tests");
    journey.needs = vec![APPROVE_ROUTE];
    world.cases.push(case("a-journey-starts", "journey-tests"));
    world.cases.push(journey);
    world
}

// behavior-alpha-14-planning: An edit of such a file in the area that holds a suite owes every Check of the suite
#[test]
fn a_file_in_no_unit_owes_every_check_of_the_suite_its_area_holds() {
    let repo = with_journeys().kept();
    edit(&repo, "journeys/notes.txt");
    let checks = ["a-journey-starts", "journey-is-walked"];
    assert_eq!(states(&repo, &checks), owed(&checks));
}

// behavior-alpha-14-planning: An edit of such a file owes no Check of a suite that does not use its area
#[test]
fn a_file_in_no_unit_leaves_a_suite_that_does_not_use_its_area_kept() {
    let repo = with_mail_text().kept();
    edit(&repo, "api/Mail/approval.txt");
    assert_eq!(state(&repo, WEBSITE_PAGE), "kept");
}

// behavior-alpha-14-planning: An edit of a unit of the role other owes every Check of the suites that use its area
#[test]
fn a_unit_of_the_role_other_owes_every_check_of_the_suites_of_its_area() {
    let mut world = payouts();
    world.area("api").units.push("sample:SamplePayouts");
    let repo = world.kept();
    edit(&repo, "api/Samples/SamplePayouts.txt");
    assert_eq!(states(&repo, &API_CHECKS), owed(&API_CHECKS));
}

// behavior-alpha-14-planning: An edit of a file in an area with no structure profile owes every Check of the suites that use the area
#[test]
fn a_file_of_an_area_with_no_profile_owes_every_check_of_the_suites_that_use_it() {
    let mut world = payouts();
    world.areas.push(plain_area("assets"));
    world.components[0].1.push("assets");
    let repo = world.kept();
    edit(&repo, "assets/readme.txt");
    assert_eq!(states(&repo, &API_CHECKS), owed(&API_CHECKS));
}

// behavior-alpha-14-planning: An edit of a file in an area that no suite uses owes every Check of the repository
#[test]
fn a_file_of_an_area_that_no_suite_uses_owes_every_check() {
    let mut world = payouts();
    world.areas.push(plain_area("bank"));
    world.components.push(("bank", vec!["bank"]));
    let repo = world.kept();
    edit(&repo, "bank/readme.txt");
    assert_eq!(states(&repo, &EVERY_CHECK), owed(&EVERY_CHECK));
}

// behavior-alpha-14-planning: An edit of a file of the area `model` changes no code part
#[test]
fn a_file_of_the_area_model_changes_no_code_part() {
    let repo = payouts().kept();
    repo.replace(
        "azimuth/capabilities/payouts/intent.md",
        "Money that a seller is owed.",
        "Money that the product owes a seller.",
    );
    let kept: BTreeMap<String, String> = EVERY_CHECK
        .iter()
        .map(|check| (check.to_string(), "kept".to_string()))
        .collect();
    assert_eq!(states(&repo, &EVERY_CHECK), kept);
}

// behavior-alpha-14-planning: An edit of a claim in a `verification.md` changes only the claim part of its Check
#[test]
fn an_edit_of_a_claim_changes_only_the_claim_part() {
    let repo = payouts().kept();
    repo.replace(
        "azimuth/capabilities/payouts/verification.md",
        &format!("The product answers for {APPROVAL}."),
        "The product records the approval.",
    );
    assert_eq!(parts_changed(&repo.check_show(APPROVAL)), vec!["claim"]);
}

// Files a suite loads

const STAND_IN: &str = "api/stand-ins/bank.json";

/// `api-tests` loads the stand-in, and `api-journeys`, which also starts `api`, does not.
fn with_stand_in() -> World {
    let mut world = payouts();
    world.area("api").loose.push("stand-ins/bank.json");
    world.suite("api-tests").loads.push(STAND_IN);
    let mut journeys = suite("api-journeys", "api", &["api"]);
    journeys.path = "api/journeys/tests".to_string();
    world.suites.push(journeys);
    let mut walked = case("journey-is-walked", "api-journeys");
    walked.needs = vec![APPROVE_ROUTE];
    world.cases.push(case("a-journey-starts", "api-journeys"));
    world.cases.push(walked);
    world
}

// behavior-alpha-14-planning: An edit of a file that a suite names under `loads` owes every Check of that suite
#[test]
fn a_loaded_file_owes_every_check_of_the_suite_that_loads_it() {
    let repo = with_stand_in().kept();
    edit(&repo, STAND_IN);
    assert_eq!(states(&repo, &API_CHECKS), owed(&API_CHECKS));
}

// behavior-alpha-14-planning: It owes no Check of a suite that does not name it, also of a suite that uses its area
#[test]
fn a_loaded_file_owes_no_check_of_a_suite_that_does_not_load_it() {
    let repo = with_stand_in().kept();
    edit(&repo, STAND_IN);
    assert_eq!(state(&repo, "journey-is-walked"), "kept");
}

// behavior-alpha-14-planning: A file that two suites name under `loads` owes the Checks of both
#[test]
fn a_file_that_two_suites_load_owes_the_checks_of_both() {
    let mut world = with_stand_in();
    world.suite("api-journeys").loads.push(STAND_IN);
    let repo = world.kept();
    edit(&repo, STAND_IN);
    let checks = [API_FLOOR, APPROVAL, REFUND, "a-journey-starts", "journey-is-walked"];
    assert_eq!(states(&repo, &checks), owed(&checks));
}

// Files that code reads by path

const TEMPLATE: &str = "api/templates/payouts.csv";

/// The slice of the approval references the unit that reads the templates.
fn with_templates() -> World {
    let mut world = payouts();
    let api = world.area("api");
    api.units.push("policy:TemplateReader");
    api.references.push(("slice:ApprovePayout", "policy:TemplateReader"));
    api.loose.push("templates/payouts.csv");
    api.further = "\n[[reads]]\nfiles = \"api/templates/**\"\nby = \"TemplateReader\"\n".to_string();
    world
}

// behavior-alpha-14-planning: An edit of a file that matches a `[[reads]]` pattern owes the Checks whose tests reach the unit in `by`
#[test]
fn a_file_read_by_path_owes_the_checks_that_reach_its_reader() {
    let repo = with_templates().kept();
    edit(&repo, TEMPLATE);
    assert_eq!(state(&repo, APPROVAL), "owed");
}

// behavior-alpha-14-planning: It owes no Check that does not reach that unit, although the Check's suite uses the file's area
#[test]
fn a_file_read_by_path_leaves_a_check_that_does_not_reach_its_reader_kept() {
    let repo = with_templates().kept();
    edit(&repo, TEMPLATE);
    assert_eq!(state(&repo, REFUND), "kept");
}

// The global fallback

// behavior-alpha-14-planning: With no `managed` folder, an edit of any unit of a code role owes every Check of the suites that use its area
#[test]
fn with_no_managed_folder_a_unit_owes_every_check_of_the_suites_of_its_area() {
    let mut world = payouts();
    world.area("api").managed = None;
    let repo = world.kept();
    edit(&repo, "api/Payouts/RefundPayout.txt");
    assert_eq!(states(&repo, &API_CHECKS), owed(&API_CHECKS));
}

// behavior-alpha-14-planning: An edit of a unit of a code role outside the managed folders owes every Check of the suites that use its area, also one whose tests do not reach it
#[test]
fn a_unit_outside_the_managed_folders_owes_checks_that_do_not_reach_it() {
    let mut world = payouts();
    let api = world.area("api");
    api.managed = Some("api/Payouts".to_string());
    api.units.push("legacy:Approvals");
    let repo = world.kept();
    edit(&repo, "api/Legacy/Approvals.txt");
    assert_eq!(states(&repo, &API_CHECKS), owed(&API_CHECKS));
}

// behavior-alpha-14-planning: An edit of a file in a managed folder that no kind claims owes every Check of the suites that use its area
#[test]
fn a_file_that_no_kind_claims_owes_every_check_of_the_suites_of_its_area() {
    let mut world = payouts();
    world.area("api").unclaimed.push("api/Stray/notes.txt");
    let repo = world.kept();
    edit(&repo, "api/Stray/notes.txt");
    assert_eq!(states(&repo, &API_CHECKS), owed(&API_CHECKS));
}

// behavior-alpha-14-planning: An edit of a file that the builder lists under `unreadable` owes every Check of the suites that use its area
#[test]
fn an_unreadable_file_owes_every_check_of_the_suites_of_its_area() {
    let mut world = payouts();
    world.area("api").unreadable.push("api/Payouts/GetPayout.txt");
    let repo = world.kept();
    edit(&repo, "api/Payouts/GetPayout.txt");
    assert_eq!(states(&repo, &API_CHECKS), owed(&API_CHECKS));
}

// behavior-alpha-14-planning: An edit of a unit in a managed folder that no link or reference reaches and no suite loads owes no Check but the floor Check
#[test]
fn a_unit_that_nothing_reaches_leaves_a_check_that_is_not_the_floor_kept() {
    let mut world = payouts();
    world.area("api").units.push("shared:PayoutExport");
    let repo = world.kept();
    edit(&repo, "api/Shared/PayoutExport.txt");
    let checks = [APPROVAL, REFUND, WEBSITE_PAGE, SENDING];
    let kept: BTreeMap<String, String> = checks
        .iter()
        .map(|check| (check.to_string(), "kept".to_string()))
        .collect();
    assert_eq!(states(&repo, &checks), kept);
}

// Checks that are not narrowed

// behavior-alpha-14-planning: When a test of a Check has a route that the builder could not read, an edit of any slice owes the Check
#[test]
fn an_unread_route_of_a_test_owes_the_check_after_any_slice() {
    let mut world = payouts();
    world.case(APPROVAL).unread = true;
    let repo = world.kept();
    edit(&repo, "api/Payouts/RefundPayout.txt");
    assert_eq!(state(&repo, APPROVAL), "owed");
}

// behavior-alpha-14-planning: So does a route that the builder could not read in apparatus that the test reaches
#[test]
fn an_unread_route_in_apparatus_owes_the_check_after_any_slice() {
    let mut world = payouts();
    world.area("api").units.push("harness:PayoutHarness");
    world.case(APPROVAL).references = vec!["harness:PayoutHarness"];
    let repo = world.repository();
    // The builder names an unread call by the unit that holds it, here the apparatus.
    let graph = repo.beside("api.json");
    let mut document: Value = serde_json::from_str(&std::fs::read_to_string(&graph).unwrap()).unwrap();
    document["unread"] = json!([{ "unit": "PayoutHarness", "file": "api/harness/PayoutHarness.txt",
        "line": 2, "reason": "the route is built" }]);
    repo.write_graph("api.json", &document);
    repo.run_json(&[], 0);
    edit(&repo, "api/Payouts/RefundPayout.txt");
    assert_eq!(state(&repo, APPROVAL), "owed");
}

// behavior-alpha-14-planning: When a test of a Check needs a route that no unit offers, an edit of any slice owes the Check
#[test]
fn a_need_with_no_offer_owes_the_check_after_any_slice() {
    let mut world = payouts();
    world.case(APPROVAL).needs.push("api: GET /api/payouts/{id}/history");
    let repo = world.kept();
    edit(&repo, "api/Payouts/RefundPayout.txt");
    assert_eq!(state(&repo, APPROVAL), "owed");
}

// behavior-alpha-14-planning: A need on a component that the suite does not start, with no offer, leaves the Check narrowed
#[test]
fn a_need_on_a_component_that_is_not_started_leaves_the_check_narrowed() {
    let mut world = payouts();
    world.case(APPROVAL).needs.push("worker: POST /api/payouts/send");
    let repo = world.kept();
    edit(&repo, "api/Payouts/RefundPayout.txt");
    assert_eq!(state(&repo, APPROVAL), "kept");
}

// behavior-alpha-14-planning: When the builder of an area fails, every file of the area owes every Check of the suites that use it
#[test]
fn a_failed_builder_owes_every_check_of_the_suites_of_its_area() {
    let mut world = payouts();
    world.area("api").fails = true;
    let repo = world.kept();
    edit(&repo, "api/Payouts/RefundPayout.txt");
    assert_eq!(states(&repo, &API_CHECKS), owed(&API_CHECKS));
}

/// The test file of the Check `export-is-recorded` is one that the builder could not read.
fn with_unread_test() -> World {
    let mut world = payouts();
    let mut export = case("export-is-recorded", "api-tests");
    export.unreadable = true;
    world.cases.push(export);
    world
}

// behavior-alpha-14-planning: A Check with a marker in a file that the builder lists under `unreadable` is owed by every edit
#[test]
fn a_check_with_a_marker_in_an_unreadable_file_is_owed_by_every_edit() {
    let repo = with_unread_test().kept();
    edit(&repo, "website/Payouts/PayoutPage.txt");
    assert_eq!(state(&repo, "export-is-recorded"), "owed");
}

// behavior-alpha-14-planning: The other Checks of that suite stay narrowed
#[test]
fn the_other_checks_of_a_suite_with_an_unread_marker_stay_narrowed() {
    let repo = with_unread_test().kept();
    edit(&repo, "api/Payouts/RefundPayout.txt");
    assert_eq!(state(&repo, APPROVAL), "kept");
}

// behavior-alpha-14-planning: A page that a browser test opens and that calls a route no unit offers leaves the Check unnarrowed
#[test]
fn a_page_that_calls_a_route_with_no_offer_leaves_the_check_unnarrowed() {
    let mut world = payouts();
    world.suite("website-tests").starts.push("api");
    world
        .area("website")
        .needs
        .push(("slice:PayoutPage", "api: GET /api/payouts/{id}/history"));
    let repo = world.kept();
    edit(&repo, "api/Payouts/RefundPayout.txt");
    assert_eq!(state(&repo, WEBSITE_PAGE), "owed");
}

// behavior-alpha-14-planning: A need on a component that another repository builds leaves the Check narrowed
#[test]
fn a_need_on_a_component_of_another_repository_leaves_the_check_narrowed() {
    let mut world = payouts();
    world.other_repository = Some("ledger");
    let mut ledger = plain_area("ledger");
    ledger.repository = "ledger";
    world.areas.push(ledger);
    world.components.push(("ledger", vec!["ledger"]));
    world.suite("api-tests").starts.push("ledger");
    world.case(APPROVAL).needs.push("ledger: POST /api/entries");
    let repo = world.kept();
    edit(&repo, "api/Payouts/RefundPayout.txt");
    assert_eq!(state(&repo, APPROVAL), "kept");
}

// behavior-alpha-14-planning: An edit of a file in no area owes every Check of the repository
#[test]
fn a_file_in_no_area_owes_every_check() {
    let repo = payouts().kept();
    repo.write("website-services/client.txt", "a folder that no area mounts\n");
    assert_eq!(states(&repo, &EVERY_CHECK), owed(&EVERY_CHECK));
}

// behavior-alpha-14-planning: An edit of a file in no unit of an area with no structure profile that builds no component owes every Check of the repository, also when the area holds a suite
#[test]
fn a_file_of_an_area_with_no_profile_and_no_component_owes_every_check() {
    let mut world = payouts();
    world.areas.push(plain_area("apphost"));
    world.suites.push(suite("apphost-tests", "apphost", &["api"]));
    world.cases.push(case("apphost-is-wired", "apphost-tests"));
    let repo = world.kept();
    edit(&repo, "apphost/readme.txt");
    assert_eq!(states(&repo, &EVERY_CHECK), owed(&EVERY_CHECK));
}

// The schema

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

// behavior-alpha-14-planning: A kind of the role global with `schema = true` is read with no reading error
#[test]
fn a_global_kind_with_schema_is_read() {
    let repo = with_migrations().repository();
    repo.azimuth(&["structure", "units"]).expect_status(0);
}

// behavior-alpha-14-planning: `schema = true` on a kind of another role is a reading error
#[test]
fn schema_on_a_kind_of_another_role_is_a_reading_error() {
    let repo = payouts().repository();
    let profile = "azimuth/structure/api.toml";
    repo.replace(
        profile,
        "name = \"shared\"\nrole = \"shared\"\n",
        "name = \"shared\"\nrole = \"shared\"\nschema = true\n",
    );
    let line = repo.line_of(profile, "schema = true");
    repo.expect_reading_error(Some(profile), Some(line));
}

// behavior-alpha-14-planning: A new migration owes no Check of a suite that does not start the component of the schema
#[test]
fn a_new_migration_leaves_a_suite_that_does_not_start_its_component_kept() {
    let repo = with_migrations().kept();
    repo.write(MIGRATION, UNIT_TEXT);
    assert_eq!(state(&repo, SENDING), "kept");
}

// behavior-alpha-14-planning: A new migration owes every Check of a suite that names the migrations under `loads`
#[test]
fn a_new_migration_owes_every_check_of_a_suite_that_loads_the_migrations() {
    let mut world = with_migrations();
    world.suite("worker-tests").loads.push("api/Migrations/**");
    let repo = world.kept();
    repo.write(MIGRATION, UNIT_TEXT);
    assert_eq!(states(&repo, &WORKER_CHECKS), owed(&WORKER_CHECKS));
}

// Library areas

const CLOCK: &str = "domain/Root/PayoutClock.txt";
const HOLIDAYS: &str = "domain/holidays.json";

/// The library area `domain`, which `api` and `worker` reach and `website` does not. Its global
/// unit `PayoutClock` uses `ClockSettings` and is referenced by no code.
fn with_domain() -> World {
    let mut world = payouts();
    let mut domain = area("domain");
    domain.units = vec!["shared:Money", "root:PayoutClock", "shared:ClockSettings"];
    domain.references = vec![("root:PayoutClock", "shared:ClockSettings")];
    domain.loose.push("holidays.json");
    world.areas.push(domain);
    for (from_area, from) in [("api", "slice:RefundPayout"), ("worker", "slice:SendPayouts")] {
        world.area(from_area).across.push((from, "domain", "shared:Money"));
    }
    world
}

const REACHING_CHECKS: [&str; 5] = [API_FLOOR, APPROVAL, REFUND, WORKER_FLOOR, SENDING];

// behavior-alpha-14-planning: An edit of a global unit of a library area owes every Check of a suite that starts a component that reaches the library
#[test]
fn a_global_unit_of_a_library_owes_the_suites_of_the_components_that_reach_it() {
    let repo = with_domain().kept();
    edit(&repo, CLOCK);
    assert_eq!(states(&repo, &REACHING_CHECKS), owed(&REACHING_CHECKS));
}

// behavior-alpha-14-planning: An edit of a unit that such a global unit uses owes the same Checks
#[test]
fn a_unit_that_a_library_global_unit_uses_owes_the_same_checks() {
    let repo = with_domain().kept();
    edit(&repo, "domain/Shared/ClockSettings.txt");
    assert_eq!(states(&repo, &REACHING_CHECKS), owed(&REACHING_CHECKS));
}

// behavior-alpha-14-planning: It owes no Check of a suite that starts no component that reaches the library
#[test]
fn a_global_unit_of_a_library_leaves_a_suite_that_does_not_reach_it_kept() {
    let repo = with_domain().kept();
    edit(&repo, CLOCK);
    assert_eq!(state(&repo, WEBSITE_PAGE), "kept");
}

/// The library area `data`, with a migration kind, which these slices reference.
fn with_data(callers: &[(&'static str, &'static str)]) -> World {
    let mut world = payouts();
    let mut data = area("data");
    data.schema = true;
    data.units = vec!["shared:PayoutsDbContext", "migration:0001"];
    data.later.push("migration:0002");
    world.areas.push(data);
    for (from_area, from) in callers {
        world
            .area(from_area)
            .across
            .push((from, "data", "shared:PayoutsDbContext"));
    }
    world
}

const DATA_MIGRATION: &str = "data/Migrations/0002.txt";

// behavior-alpha-14-planning: A new migration in a library area owes every Check of a suite that starts a component that reaches the library, also one whose tests reach no table
#[test]
fn a_new_migration_of_a_library_owes_every_check_of_a_reaching_suite() {
    let repo = with_data(&[("api", "slice:RefundPayout")]).kept();
    repo.write(DATA_MIGRATION, UNIT_TEXT);
    assert_eq!(states(&repo, &API_CHECKS), owed(&API_CHECKS));
}

// behavior-alpha-14-planning: The schema units of a library area are the schema of each component that reaches the library
#[test]
fn the_schema_of_a_library_is_the_schema_of_each_component_that_reaches_it() {
    let repo = with_data(&[("api", "slice:RefundPayout"), ("worker", "slice:SendPayouts")]).kept();
    edit(&repo, "data/Migrations/0001.txt");
    assert_eq!(
        states(&repo, &[APPROVAL, SENDING, WEBSITE_PAGE]),
        expected(&[(APPROVAL, "owed"), (SENDING, "owed"), (WEBSITE_PAGE, "kept")])
    );
}

// behavior-alpha-14-planning: A new migration in a library area that `worker` reaches owes every Check of `worker-tests`, with no `loads` entry
#[test]
fn a_new_migration_of_a_library_that_worker_reaches_owes_the_worker_checks() {
    let repo = with_data(&[("worker", "slice:SendPayouts")]).kept();
    repo.write(DATA_MIGRATION, UNIT_TEXT);
    assert_eq!(states(&repo, &WORKER_CHECKS), owed(&WORKER_CHECKS));
}

// behavior-alpha-14-planning: An edit of a file in no unit of a library area owes every Check of a suite that starts a component that reaches the library
#[test]
fn a_file_in_no_unit_of_a_library_owes_the_suites_of_the_components_that_reach_it() {
    let repo = with_domain().kept();
    edit(&repo, HOLIDAYS);
    assert_eq!(states(&repo, &REACHING_CHECKS), owed(&REACHING_CHECKS));
}

// behavior-alpha-14-planning: It owes every Check of the suite that the library area holds
#[test]
fn a_file_in_no_unit_of_a_library_owes_the_suite_that_the_library_holds() {
    let mut world = with_domain();
    world.suites.push(suite("domain-tests", "domain", &[]));
    let mut rounding = case("money-is-rounded", "domain-tests");
    rounding.references = vec!["shared:Money"];
    world.cases.push(case("a-money-is-made", "domain-tests"));
    world.cases.push(rounding);
    let repo = world.kept();
    edit(&repo, HOLIDAYS);
    let checks = ["a-money-is-made", "money-is-rounded"];
    assert_eq!(states(&repo, &checks), owed(&checks));
}

// behavior-alpha-14-planning: It owes no Check of a suite that starts no such component and stands in another area
#[test]
fn a_file_in_no_unit_of_a_library_leaves_a_suite_that_does_not_reach_it_kept() {
    let repo = with_domain().kept();
    edit(&repo, HOLIDAYS);
    assert_eq!(state(&repo, WEBSITE_PAGE), "kept");
}

// behavior-alpha-14-planning: An edit of a unit of a code role outside the managed folders of a library area owes every Check of the suites that use the library area
#[test]
fn a_unit_outside_the_managed_folders_of_a_library_owes_the_suites_that_use_it() {
    let mut world = with_domain();
    let domain = world.area("domain");
    domain.managed = Some("domain/Shared".to_string());
    domain.units.push("legacy:Fees");
    let repo = world.kept();
    edit(&repo, "domain/Legacy/Fees.txt");
    assert_eq!(states(&repo, &REACHING_CHECKS), owed(&REACHING_CHECKS));
}

// behavior-alpha-14-planning: A component that reaches the library only through a second library area makes its suites use both
#[test]
fn a_component_uses_a_library_that_it_reaches_through_another() {
    let mut world = with_domain();
    let mut rates = area("rates");
    rates.units = vec!["shared:Rate"];
    rates.loose.push("rates.json");
    world.areas.push(rates);
    world
        .area("domain")
        .across
        .push(("shared:Money", "rates", "shared:Rate"));
    let repo = world.kept();
    edit(&repo, "rates/rates.json");
    assert_eq!(states(&repo, &REACHING_CHECKS), owed(&REACHING_CHECKS));
}

/// The library area `rates`, which no code references.
fn with_unreached_library() -> World {
    let mut world = payouts();
    let mut rates = area("rates");
    rates.units = vec!["shared:Rate"];
    rates.loose.push("rates.json");
    // Its unit is outside managed folders, so that nothing is reported as unreached code.
    rates.managed = None;
    world.areas.push(rates);
    world
}

// behavior-alpha-14-planning: When the builder of an area of a component fails, a suite that starts that component uses every library area
#[test]
fn a_failed_builder_makes_the_suites_of_its_component_use_every_library() {
    let mut world = with_unreached_library();
    world.area("api").fails = true;
    let repo = world.kept();
    edit(&repo, "rates/rates.json");
    assert_eq!(states(&repo, &API_CHECKS), owed(&API_CHECKS));
}

// behavior-alpha-14-planning: An edit of a file in no unit of a library area that no component reaches and that holds no suite owes every Check of the repository
#[test]
fn a_file_of_a_library_that_nothing_uses_owes_every_check() {
    let repo = with_unreached_library().kept();
    edit(&repo, "rates/rates.json");
    assert_eq!(states(&repo, &EVERY_CHECK), owed(&EVERY_CHECK));
}

// behavior-alpha-14-planning: An edit of a file in no unit of a library area owes no Check of a suite that uses only areas of components, although every suite uses an area with no structure profile that builds no component
#[test]
fn a_library_is_not_used_by_every_suite_as_an_area_with_no_profile_is() {
    let mut world = with_domain();
    world.areas.push(plain_area("apphost"));
    let repo = world.kept();
    edit(&repo, HOLIDAYS);
    assert_eq!(state(&repo, WEBSITE_PAGE), "kept");
}
