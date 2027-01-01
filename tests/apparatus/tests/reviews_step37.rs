//! Step 37 of docs/increments/alpha-14-reviews.md: review records, and reviews that are current
//! or stale. The examples are the invented payouts product.
//!
//! Two fixtures stand here. `payouts` is the sample with areas that no structure profile reads.
//! `World` is the one of step 36, whose areas have a structure profile and whose builder is
//! `test-graph-builder`.
//!
//! The list names the fields of `review-1` and not the shape of `parts`, so the tests take it as
//! an object from part to digest or as a list of `part` and `digest`. It does not name the field
//! that holds the `file-1` id of a read file, so any field of the entry may hold it.

use std::collections::BTreeMap;

use azimuth_tests::*;
use serde_json::Value;

// The fixture of step 36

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

/// `api` with two slices and a policy that nothing references, and the entry `Kind: slice`.
fn every_slice() -> World {
    let mut world = World::new();
    world.unit("api", "slice:ApprovePayout");
    world.unit("api", "slice:RefundPayout");
    world.unit("api", "policy:ApprovalPolicy");
    world.root("Kind: slice, in api");
    world
}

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

// The profiled world

fn every_slice_recorded() -> (World, Repo) {
    let world = every_slice();
    let repo = world.repo();
    accept(&repo, APPROVAL, "reviewer-1");
    (world, repo)
}

/// The world as it is, with one accepted round on the approval.
fn recorded(world: &World) -> Repo {
    let repo = world.repo();
    accept(&repo, APPROVAL, "reviewer-1");
    assert_current(&repo, APPROVAL);
    repo
}

fn break_the_builder(repo: &Repo) {
    repo.replace(API_PROFILE, ".json\"", ".json --fail broken\"");
    repo.commit_all("the builder of api fails");
}

// Running a command with standard input

fn run_with_input(repo: &Repo, args: &[&str], input: &str) -> Output {
    let path = repo.beside("review-input.json");
    std::fs::write(&path, input).expect("the input file");
    let mut command = repo.azimuth_command(args);
    command.stdin(std::fs::File::open(&path).expect("the input file"));
    let output = command.output().expect("azimuth starts");
    Output {
        status: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

fn record(repo: &Repo, requirement: &str, reviewer: &str, input: &Value) -> Output {
    run_with_input(repo, &["review", "record", requirement, "--reviewer", reviewer], &input.to_string())
}

fn record_agent(repo: &Repo, requirement: &str, reviewer: &str, model: &str, effort: &str, input: &Value) -> Output {
    let args = ["review", "record", requirement, "--reviewer", reviewer, "--model", model, "--effort", effort];
    run_with_input(repo, &args, &input.to_string())
}

/// Every `review-1` record of the store and the outbox, the oldest first.
fn rounds(repo: &Repo) -> Vec<Value> {
    let mut found: Vec<Value> = repo.records().into_iter().map(|(_, value)| value).filter(|value| value["format"] == "review-1").collect();
    found.sort_by_key(|record| record["at"].as_str().unwrap_or_default().to_string());
    found
}

/// Records one round that must succeed and returns the one record it added.
#[track_caller]
fn recorded_by(repo: &Repo, run: impl FnOnce() -> Output) -> Value {
    let before = rounds(repo);
    run().expect_status(0);
    let mut added: Vec<Value> = rounds(repo).into_iter().filter(|record| !before.contains(record)).collect();
    assert_eq!(added.len(), 1, "one round adds one record: {added:#?}");
    added.remove(0)
}

#[track_caller]
fn round(repo: &Repo, requirement: &str, reviewer: &str, input: &Value) -> Value {
    recorded_by(repo, || record(repo, requirement, reviewer, input))
}

#[track_caller]
fn accept(repo: &Repo, requirement: &str, reviewer: &str) -> Value {
    round(repo, requirement, reviewer, &json!([]))
}

/// The round ends with status 2 and adds no record. Returns what the command printed.
#[track_caller]
fn refused(repo: &Repo, requirement: &str, input: &Value) -> String {
    let before = rounds(repo).len();
    let output = record(repo, requirement, "reviewer-1", input);
    output.expect_status(2);
    assert_eq!(rounds(repo).len(), before, "a refused round writes no record: {}", output.text());
    output.text()
}

fn issue(file: &str) -> Value {
    json!({ "kind": "issue", "question": "choices", "files": [file], "text": "A slice checks the role by itself." })
}

// What status says

fn requirement_of(repo: &Repo, requirement: &str) -> Value {
    let status = repo.status_json();
    status["requirements"]
        .as_array()
        .and_then(|entries| entries.iter().find(|entry| entry["id"] == requirement))
        .unwrap_or_else(|| panic!("status has no `{requirement}`: {status:#}"))
        .clone()
}

fn review_of(repo: &Repo, requirement: &str) -> Value {
    requirement_of(repo, requirement)["review"].clone()
}

#[track_caller]
fn assert_current(repo: &Repo, requirement: &str) {
    let review = review_of(repo, requirement);
    assert_eq!(review["state"], "current", "{requirement}: {review:#}");
    assert!(review.get("reason").is_none(), "{requirement}: {review:#}");
}

#[track_caller]
fn assert_owed(repo: &Repo, requirement: &str, reason: &str) -> Value {
    let review = review_of(repo, requirement);
    assert_eq!(review["state"], "owed", "{requirement}: {review:#}");
    assert_eq!(review["reason"], reason, "{requirement}: {review:#}");
    review
}

#[track_caller]
fn assert_stale(repo: &Repo, requirement: &str) -> Value {
    assert_owed(repo, requirement, "stale")
}

/// The digest of each part that a record holds.
fn parts_of(record: &Value) -> BTreeMap<String, String> {
    let parts = &record["body"]["parts"];
    let found: BTreeMap<String, String> = match parts {
        Value::Object(map) => map.iter().map(|(part, digest)| (part.clone(), digest.as_str().unwrap_or_default().to_string())).collect(),
        Value::Array(entries) => entries
            .iter()
            .map(|entry| (entry["part"].as_str().unwrap_or_default().to_string(), entry["digest"].as_str().unwrap_or_default().to_string()))
            .collect(),
        _ => BTreeMap::new(),
    };
    assert!(!found.is_empty(), "the record holds no parts: {record:#}");
    found
}

fn is_watch_digest(text: &str) -> bool {
    text.strip_prefix("watch-1:").is_some_and(|hex| hex.len() == 64 && hex.chars().all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)))
}

fn brief_document(repo: &Repo, requirement: &str) -> Value {
    let output = repo.azimuth(&["review", "brief", requirement, "--json"]);
    output.expect_status(0);
    output.json()
}

/// Appends a line to a file and commits it.
fn edit(repo: &Repo, file: &str) {
    repo.append(file, "// an edit\n");
    repo.commit_all("an edit");
}

fn change(repo: &Repo, file: &str, from: &str, to: &str) {
    repo.replace(file, from, to);
    repo.commit_all("an edit");
}

// The payouts product on the sample

const LISTED: &str = "approvals-are-listed";
const REFUNDED: &str = "refunds-are-made";
const CACHED: &str = "a-changed-limit-is-used-within-a-minute";

const INTENT: &str = "azimuth/capabilities/payouts/approval/intent.md";
const VERIFICATION: &str = "azimuth/capabilities/payouts/approval/verification.md";
const REALIZATION: &str = "azimuth/capabilities/payouts/approval/realization.md";
const ABOVE_REALIZATION: &str = "azimuth/capabilities/payouts/realization.md";
const CACHE_INTENT: &str = "azimuth/mechanisms/limit-cache/intent.md";

const POLICY: &str = "src/Auth/ApprovalPolicy.cs";
const CACHE_CODE: &str = "src/Limits/CachedLimits.cs";
const UNWATCHED: &str = "src/Money.cs";
const PROGRAM: &str = "src/Program.cs";
const NOTES: &str = "docs/notes.txt";
const IMPORTS: &str = "src/Payouts/ImportPayouts.cs";
const APPROVE_TESTS: &str = "suites/api-tests/approve.test";

const FOCUS: &str = "can a support agent approve a payout by any other path?";
const SECOND_FOCUS: &str = "can an approved payout change its amount?";

fn marker(check: &str) -> String {
    format!("test: {check}\n# Check: {check}\noutcome: passed\n")
}

fn payouts() -> Repo {
    let repo = Repo::sample();
    repo.add_text_suite("api-tests", "");
    repo.replace(PROJECT_FILE, "name = \"api-tests\"\n", "name = \"api-tests\"\nabout = \"The API from its build, on a real Postgres.\"\n");
    repo.write("azimuth/capabilities/payouts/intent.md", "# Payouts\n\nPayouts sends money to partners.\n");
    repo.write(ABOVE_REALIZATION, "- Choice: every payout keeps its amount in cents.\n  A fraction would be rounded twice.\n");
    repo.write(
        INTENT,
        "# Approval

Finance approves each payout.

### Requirement: payout-is-approved-only-by-finance
Only a person of finance approves a payout.
Reason: a payout that anyone approves can be theft.

#### Scenario: finance-approval-is-accepted
A person of finance approves a payout. It is approved.

#### Scenario: support-approval-is-refused
A support agent approves a payout. It is refused.

### Requirement: approvals-are-listed
Finance sees every approval.
Reason: an approval must be found later.

#### Scenario: approval-appears-in-the-list
A payout is approved. The list names it.
",
    );
    repo.write(
        VERIFICATION,
        "### Requirement: payout-is-approved-only-by-finance
Review: required

#### Scenario: finance-approval-is-accepted
- Check: finance-approval-is-accepted
  Suite: api-tests
  Through the API, finance approves a payout and reads it approved.

#### Scenario: support-approval-is-refused
- Check: support-approval-is-refused
  Suite: api-tests
  Through the API, a support agent's approval answers 403.

### Requirement: approvals-are-listed
Review: required

#### Scenario: approval-appears-in-the-list
- Check: approval-appears-in-the-list
  Suite: api-tests
  Through the API, an approved payout stands in the list.
",
    );
    repo.write(
        REALIZATION,
        "- Choice: the approval policy decides every approval.
  A slice that checks the role by itself would drift from the policy.

### Requirement: payout-is-approved-only-by-finance
Unit: file src/Auth/ApprovalPolicy.cs, in all
Mechanism: limit-cache
Search: text \"ApprovePayout\" in docs/**
Search: lines \"app\\.Use\" in src/Program.cs

- Choice: a refused approval is logged.
  An auditor asks for it.

### Requirement: approvals-are-listed
Unit: file src/Lists/ApprovalList.cs, in all
",
    );
    repo.write("azimuth/capabilities/refunds/intent.md", "# Refunds\n\n### Requirement: refunds-are-made\nA refund returns money.\nReason: a partner relies on it.\n\n#### Scenario: refund-returns-money\nMoney returns.\n");
    repo.write("azimuth/capabilities/refunds/verification.md", "### Requirement: refunds-are-made\nReview: required\n");
    repo.write("azimuth/capabilities/refunds/realization.md", "### Requirement: refunds-are-made\nUnit: file src/Refunds.cs, in all\n");
    repo.write(
        CACHE_INTENT,
        "# Mechanism: limit-cache\n\nThe cache serves the limits.\n\n### Requirement: a-changed-limit-is-used-within-a-minute\nA changed limit is used soon.\nReason: a payout relies on it.\n\n#### Scenario: changed-limit-is-seen\nThe limit is seen.\n",
    );
    repo.write("azimuth/mechanisms/limit-cache/verification.md", "### Requirement: a-changed-limit-is-used-within-a-minute\nReview: required\n");
    repo.write(
        "azimuth/mechanisms/limit-cache/realization.md",
        "# Mechanism: limit-cache\nUnit: file src/Limits/CachedLimits.cs, in all\n\n- Choice: the limits are kept in memory for a minute.\n  A lock would cost a round trip.\n",
    );
    for file in [POLICY, "src/Lists/ApprovalList.cs", "src/Refunds.cs", CACHE_CODE, UNWATCHED, "src/Payouts/ApprovePayout.cs"] {
        repo.write(file, &format!("// {file}\n"));
    }
    repo.write(IMPORTS, "// imports payouts\n");
    repo.write(NOTES, "ApprovePayout is the slice of an approval\n");
    repo.write("docs/other.txt", "the money type\n");
    repo.write(PROGRAM, "var app = builder.Build();\napp.UseAuthentication();\napp.Run();\n");
    repo.write(APPROVE_TESTS, &marker("finance-approval-is-accepted"));
    repo.write("suites/api-tests/refuse.test", &marker("support-approval-is-refused"));
    repo.write("suites/api-tests/list.test", &marker("approval-appears-in-the-list"));
    repo.commit_all("the payouts product");
    repo
}

/// The payouts product with one accepted round on the approval.
fn approved() -> Repo {
    let repo = payouts();
    accept(&repo, APPROVAL, "reviewer-1");
    assert_current(&repo, APPROVAL);
    repo
}

fn with_focus(lines: &[&str]) -> Repo {
    let repo = payouts();
    let focus: String = lines.iter().map(|line| format!("Focus: {line}\n")).collect();
    change(&repo, VERIFICATION, "Review: required\n", &format!("Review: required\n{focus}"));
    repo
}

fn answer(question: &str, answer: &str) -> Value {
    json!({ "kind": "focus", "question": question, "answer": answer })
}

fn addition(line: &str) -> Value {
    json!({ "kind": "addition", "line": line })
}

// The records

// behavior-alpha-14-reviews: `azimuth review record <requirement> --reviewer <name>` with an empty list on standard input records one round with the outcome accepted
#[test]
fn an_empty_list_records_an_accepted_round() {
    let repo = payouts();
    assert!(rounds(&repo).is_empty());
    let record = accept(&repo, APPROVAL, "reviewer-1");
    assert_eq!(record["body"]["outcome"], "accepted", "{record:#}");
    assert_eq!(record["body"]["round"], 1, "{record:#}");
    assert_eq!(record["body"]["kind"], "requirement", "{record:#}");
    assert_eq!(rounds(&repo).len(), 1);
}

// behavior-alpha-14-reviews: A round with an issue on standard input records the outcome issues
#[test]
fn a_round_with_an_issue_records_issues() {
    let repo = payouts();
    let record = round(&repo, APPROVAL, "reviewer-1", &json!([issue(POLICY)]));
    assert_eq!(record["body"]["outcome"], "issues", "{record:#}");
    let remark = json!([{ "kind": "remark", "question": "extra", "files": [POLICY], "text": "The name could be clearer." }]);
    let record = round(&repo, LISTED, "reviewer-1", &remark);
    assert_eq!(record["body"]["outcome"], "accepted", "a remark is no issue: {record:#}");
}

// behavior-alpha-14-reviews: The round is one record of the format `review-1`
#[test]
fn a_round_is_one_review_record() {
    let repo = payouts();
    let before = repo.records().len();
    let record = accept(&repo, APPROVAL, "reviewer-1");
    assert_eq!(repo.records().len(), before + 1, "the round writes one record only");
    assert_eq!(record["format"], "review-1");
    let fields: Vec<&str> = record.as_object().expect("an object").keys().map(String::as_str).collect();
    assert_eq!(set_of(&fields), set_of(&["format", "actor", "at", "subjects", "body"]), "{record:#}");
}

// behavior-alpha-14-reviews: The record is written to the outbox, and `azimuth sync` moves it into the store
#[test]
fn the_record_waits_in_the_outbox_until_sync_moves_it() {
    let repo = payouts();
    let store = repo.store();
    std::fs::create_dir_all(&store).expect("the store");
    make_unwritable(&store);
    let output = record(&repo, APPROVAL, "reviewer-1", &json!([]));
    set_mode(&store, 0o755);
    output.expect_status(0);
    let waiting = repo.outbox_files();
    assert_eq!(waiting.len(), 1, "{waiting:?}");
    assert!(files_under(&store).is_empty());
    repo.azimuth(&["sync"]).expect_status(0);
    assert!(repo.outbox_files().is_empty());
    let moved: Vec<_> = repo.store_files().iter().filter_map(|file| file.file_name().map(|name| name.to_owned())).collect();
    assert_eq!(moved, vec![waiting[0].file_name().expect("a name").to_owned()]);
}

// behavior-alpha-14-reviews: The file name of the record is the SHA-256 of its canonical bytes
#[test]
fn the_record_is_named_by_its_canonical_bytes() {
    let repo = payouts();
    accept(&repo, APPROVAL, "reviewer-1");
    let found: Vec<_> = repo.records().into_iter().filter(|(_, value)| value["format"] == "review-1").collect();
    assert_eq!(found.len(), 1);
    let (path, value) = &found[0];
    let bytes = std::fs::read(path).expect("the record");
    assert_eq!(String::from_utf8_lossy(&bytes), canonical_json(value), "the bytes are the canonical form");
    assert_eq!(path.file_name().and_then(|name| name.to_str()), Some(format!("{}.json", sha256_hex(&bytes)).as_str()));
}

// behavior-alpha-14-reviews: The record's `actor` is `this machine` and its body holds the reviewer's name
#[test]
fn the_actor_is_this_machine_and_the_body_names_the_reviewer() {
    let repo = payouts();
    let record = accept(&repo, APPROVAL, "dana");
    assert_eq!(record["actor"], "this machine", "{record:#}");
    assert_eq!(record["body"]["reviewer"]["name"], "dana", "{record:#}");
}

// behavior-alpha-14-reviews: The record's subject is the Requirement, by its id
#[test]
fn the_subject_is_the_requirement() {
    let repo = payouts();
    let record = accept(&repo, LISTED, "reviewer-1");
    let subjects = record["subjects"].as_array().expect("subjects");
    assert_eq!(subjects.len(), 1, "{record:#}");
    assert_eq!(subjects[0]["kind"], "requirement", "{record:#}");
    assert_eq!(subjects[0]["name"], LISTED, "{record:#}");
}

// behavior-alpha-14-reviews: The record holds one digest for each part that the review watches
#[test]
fn the_record_holds_a_digest_for_each_part() {
    let repo = payouts();
    let brief = brief_document(&repo, APPROVAL);
    let watched: Vec<String> = brief["watches"]
        .as_array()
        .expect("the parts")
        .iter()
        .filter(|part| part.as_object().is_some_and(|part| part.len() > 1))
        .map(|part| part["part"].as_str().unwrap_or_default().to_string())
        .collect();
    assert!(watched.len() >= 6, "{brief:#}");
    let first = parts_of(&accept(&repo, APPROVAL, "reviewer-1"));
    for part in &watched {
        assert!(first.contains_key(part), "no digest of `{part}`: {first:#?}");
    }
    edit(&repo, APPROVE_TESTS);
    let second = parts_of(&accept(&repo, APPROVAL, "reviewer-1"));
    let changed: Vec<&str> = first.keys().filter(|part| first.get(*part) != second.get(*part)).map(String::as_str).collect();
    assert_eq!(changed, ["tests"], "{first:#?}\n{second:#?}");
}

// behavior-alpha-14-reviews: Each digest of a part, and the digest of the record's subject, is written with the scheme `watch-1`
#[test]
fn the_digests_are_written_with_watch_1() {
    let repo = payouts();
    let brief = brief_document(&repo, APPROVAL);
    let record = accept(&repo, APPROVAL, "reviewer-1");
    let parts = parts_of(&record);
    for (part, digest) in &parts {
        assert!(is_watch_digest(digest), "{part}: {digest}");
    }
    let subject = record["subjects"][0]["digest"].as_str().expect("the digest of the subject");
    assert!(is_watch_digest(subject), "{subject}");
    let lines: String = brief["watches"]
        .as_array()
        .expect("the parts")
        .iter()
        .filter_map(|part| part["part"].as_str())
        .filter_map(|part| parts.get(part).map(|digest| format!("{part} {digest}\n")))
        .collect();
    assert_eq!(subject, format!("watch-1:{}", sha256_hex(lines.as_bytes())), "the subject combines the parts in their order");
}

// behavior-alpha-14-reviews: The record holds the digest of every file the round read
#[test]
fn the_record_holds_the_id_of_every_file_read() {
    let repo = payouts();
    let brief = brief_document(&repo, APPROVAL);
    let watched: Vec<&str> = brief["read"].as_array().expect("read").iter().filter_map(|entry| entry["file"].as_str()).collect();
    assert!(watched.contains(&POLICY) && watched.contains(&APPROVE_TESTS), "{brief:#}");
    let record = accept(&repo, APPROVAL, "reviewer-1");
    let read = record["body"]["read"].as_array().unwrap_or_else(|| panic!("no `read`: {record:#}"));
    for file in &watched {
        let entry = read.iter().find(|entry| entry["path"] == *file).unwrap_or_else(|| panic!("{file} is not in `read`: {record:#}"));
        let id = format!("file-1:{}", repo.git(&["hash-object", file]).trim());
        assert!(all_strings(entry).contains(&id), "{file} has the id {id}: {record:#}");
    }
    assert!(!read.iter().any(|entry| entry["path"] == UNWATCHED), "{record:#}");
}

// behavior-alpha-14-reviews: The record holds the commit of the round
#[test]
fn the_record_holds_the_commit() {
    let repo = payouts();
    let record = accept(&repo, APPROVAL, "reviewer-1");
    assert_eq!(record["body"]["commit"], repo.head(), "{record:#}");
}

// behavior-alpha-14-reviews: With `--model` and `--effort` the record holds the model and the effort beside the name
#[test]
fn the_model_and_the_effort_stand_beside_the_name() {
    let repo = payouts();
    let record = recorded_by(&repo, || record_agent(&repo, APPROVAL, "reviewer-1", "model-7", "high", &json!([])));
    let reviewer = &record["body"]["reviewer"];
    assert_eq!(reviewer["name"], "reviewer-1", "{record:#}");
    assert_eq!(reviewer["model"], "model-7", "{record:#}");
    assert_eq!(reviewer["effort"], "high", "{record:#}");
    let record = accept(&repo, APPROVAL, "dana");
    let reviewer = record["body"]["reviewer"].as_object().expect("the reviewer");
    assert!(!reviewer.contains_key("model") && !reviewer.contains_key("effort"), "{record:#}");
}

fn line_of<'a>(text: &'a str, pieces: &[&str]) -> &'a str {
    text.lines()
        .find(|line| pieces.iter().all(|piece| line.contains(piece)))
        .unwrap_or_else(|| panic!("no line holds {pieces:?}:\n{text}"))
}

// behavior-alpha-14-reviews: A record with a model is shown as an agent's, and one without as a person's
#[test]
fn a_model_makes_the_reviewer_an_agent() {
    let repo = payouts();
    record_agent(&repo, APPROVAL, "reviewer-1", "model-7", "high", &json!([])).expect_status(0);
    accept(&repo, APPROVAL, "dana");
    let shown = repo.azimuth(&["requirement", "show", APPROVAL]);
    shown.expect_status(0);
    let agent = line_of(&shown.stdout, &["reviewer-1"]);
    assert!(agent.contains("agent") && !agent.contains("person"), "{agent}");
    let person = line_of(&shown.stdout, &["dana"]);
    assert!(person.contains("person") && !person.contains("agent"), "{person}");
}

// behavior-alpha-14-reviews: Two rounds with the same model and effort and two names are two reviewers
#[test]
fn two_names_are_two_reviewers() {
    let repo = payouts();
    let run = |name: &str| recorded_by(&repo, || record_agent(&repo, APPROVAL, name, "model-7", "high", &json!([issue(POLICY)])));
    let first = run("reviewer-1");
    let second = run("reviewer-2");
    assert_eq!(first["body"]["round"], 1, "{first:#}");
    assert_eq!(second["body"]["round"], 1, "the other name has its own rounds: {second:#}");
    assert_eq!(second["body"]["reviewer"]["name"], "reviewer-2", "{second:#}");
    let again = run("reviewer-1");
    assert_eq!(again["body"]["round"], 2, "{again:#}");
}

// behavior-alpha-14-reviews: The record holds each issue with its question and its files
#[test]
fn the_record_holds_each_issue() {
    let repo = payouts();
    let input = json!([
        issue(POLICY),
        { "kind": "issue", "question": "scenarios", "files": [APPROVE_TESTS, POLICY], "text": "A refusal is not seen.", "line": 1 },
    ]);
    let record = round(&repo, APPROVAL, "reviewer-1", &input);
    let findings = record["body"]["findings"].as_array().unwrap_or_else(|| panic!("no findings: {record:#}"));
    assert_eq!(findings.len(), 2, "{record:#}");
    for (finding, number, question, files) in [(&findings[0], 1, "choices", vec![POLICY]), (&findings[1], 2, "scenarios", vec![APPROVE_TESTS, POLICY])] {
        assert_eq!(finding["number"], number, "{record:#}");
        assert_eq!(finding["kind"], "issue", "{record:#}");
        assert_eq!(finding["question"], question, "{record:#}");
        assert_eq!(strings_of(&finding["files"]), files, "{record:#}");
    }
    assert_eq!(findings[0]["text"], "A slice checks the role by itself.", "{record:#}");
    assert_eq!(findings[1]["line"], 1, "{record:#}");
}

// Focus questions

// behavior-alpha-14-reviews: The record holds the answer to each `Focus:` question
#[test]
fn the_record_holds_the_answer_to_each_focus_question() {
    let repo = with_focus(&[FOCUS, SECOND_FOCUS]);
    let input = json!([answer(FOCUS, "No, the import asks the policy."), answer(SECOND_FOCUS, "No, the amount is fixed.")]);
    let record = round(&repo, APPROVAL, "reviewer-1", &input);
    let answers = record["body"]["answers"].as_array().unwrap_or_else(|| panic!("no answers: {record:#}"));
    assert_eq!(answers.len(), 2, "{record:#}");
    for (question, given) in [(FOCUS, "No, the import asks the policy."), (SECOND_FOCUS, "No, the amount is fixed.")] {
        let found = answers.iter().any(|entry| entry["question"] == question && entry["answer"] == given);
        assert!(found, "no answer to {question}: {record:#}");
    }
}

// behavior-alpha-14-reviews: `azimuth review record` refuses a round whose input gives no answer to a `Focus:` question of the Requirement, and writes no record
#[test]
fn a_round_without_an_answer_is_refused() {
    let repo = with_focus(&[FOCUS]);
    refused(&repo, APPROVAL, &json!([issue(POLICY)]));
    assert!(rounds(&repo).is_empty());
    round(&repo, APPROVAL, "reviewer-1", &json!([issue(POLICY), answer(FOCUS, "No.")]));
}

// behavior-alpha-14-reviews: The refusal ends with status 2 and names each missing question
#[test]
fn the_refusal_names_each_missing_question() {
    let repo = with_focus(&[FOCUS, SECOND_FOCUS]);
    let text = refused(&repo, APPROVAL, &json!([]));
    assert!(text.contains(FOCUS) && text.contains(SECOND_FOCUS), "{text}");
    let text = refused(&repo, APPROVAL, &json!([answer(FOCUS, "No.")]));
    assert!(text.contains(SECOND_FOCUS) && !text.contains(FOCUS), "{text}");
}

// behavior-alpha-14-reviews: A second round of the same reviewer that answers no `Focus:` question is refused too
#[test]
fn a_second_round_answers_again() {
    let repo = with_focus(&[FOCUS]);
    round(&repo, APPROVAL, "reviewer-1", &json!([issue(POLICY), answer(FOCUS, "No.")]));
    edit(&repo, POLICY);
    let text = refused(&repo, APPROVAL, &json!([issue(POLICY)]));
    assert!(text.contains(FOCUS), "{text}");
    assert_eq!(rounds(&repo).len(), 1);
}

// behavior-alpha-14-reviews: An empty list on standard input for a Requirement with a `Focus:` line is refused
#[test]
fn an_empty_list_is_refused_with_a_focus_line() {
    let repo = with_focus(&[FOCUS]);
    let text = refused(&repo, APPROVAL, &json!([]));
    assert!(text.contains(FOCUS), "{text}");
    accept(&repo, LISTED, "reviewer-1");
}

// Additions

const IMPORT_LINE: &str = "Unit: file src/Payouts/ImportPayouts.cs, in all";

fn add_to_entry(repo: &Repo, line: &str) {
    repo.replace(REALIZATION, "Mechanism: limit-cache\n", &format!("{line}\nMechanism: limit-cache\n"));
    repo.commit_all("the reviewer adds a line");
}

// behavior-alpha-14-reviews: The record holds the lines that the reviewer added to the entry as the reviewer's own additions
#[test]
fn the_record_holds_the_additions() {
    let repo = payouts();
    add_to_entry(&repo, IMPORT_LINE);
    let record = round(&repo, APPROVAL, "reviewer-1", &json!([addition(IMPORT_LINE)]));
    assert!(all_strings(&record["body"]["additions"]).contains(&IMPORT_LINE.to_string()), "{record:#}");
    let record = accept(&repo, APPROVAL, "reviewer-2");
    assert!(record["body"].get("additions").is_none(), "an empty list is left out: {record:#}");
}

// behavior-alpha-14-reviews: The reviewer lists an added line as an input entry with `kind` `addition` and the line
#[test]
fn an_addition_entry_is_an_input_entry() {
    let repo = payouts();
    let search = "Search: text \"imports\" in src/**";
    add_to_entry(&repo, &format!("{IMPORT_LINE}\n{search}"));
    let record = round(&repo, APPROVAL, "reviewer-1", &json!([addition(IMPORT_LINE), addition(search)]));
    let additions = all_strings(&record["body"]["additions"]);
    assert!(additions.contains(&IMPORT_LINE.to_string()) && additions.contains(&search.to_string()), "{record:#}");
    assert_eq!(record["body"]["outcome"], "accepted", "an addition is no issue: {record:#}");
}

// behavior-alpha-14-reviews: `azimuth review record` refuses a round whose listed addition the committed entry does not hold, and writes no record
#[test]
fn a_missing_addition_is_refused() {
    let repo = payouts();
    refused(&repo, APPROVAL, &json!([addition(IMPORT_LINE)]));
    // The line of another Requirement's entry does not count.
    refused(&repo, APPROVAL, &json!([addition("Unit: file src/Lists/ApprovalList.cs, in all")]));
    add_to_entry(&repo, IMPORT_LINE);
    round(&repo, APPROVAL, "reviewer-1", &json!([addition(IMPORT_LINE)]));
}

// behavior-alpha-14-reviews: In an area that a structure profile reads, `azimuth review record` refuses an added `Unit:` line that names a `file` or `folder` unit, and writes no record
#[test]
fn a_file_or_folder_unit_is_no_addition_where_a_profile_reads() {
    let file = "Unit: file api/Payouts/RefundPayout.txt, in api";
    let folder = "Unit: folder api/Payouts, in api";
    let slice = "Unit: slice RefundPayout, in api";
    let mut world = World::approval();
    world.unit("api", "slice:RefundPayout");
    for line in [file, folder, slice] {
        world.root(line);
    }
    let repo = world.repo();
    refused(&repo, APPROVAL, &json!([addition(file)]));
    refused(&repo, APPROVAL, &json!([addition(folder)]));
    round(&repo, APPROVAL, "reviewer-1", &json!([addition(slice)]));
}

// behavior-alpha-14-reviews: In an area that no structure profile reads, an added `Unit: file` line is recorded
#[test]
fn a_file_unit_is_an_addition_where_no_profile_reads() {
    let repo = payouts();
    add_to_entry(&repo, IMPORT_LINE);
    let record = round(&repo, APPROVAL, "reviewer-1", &json!([addition(IMPORT_LINE)]));
    assert!(all_strings(&record["body"]["additions"]).contains(&IMPORT_LINE.to_string()), "{record:#}");
}

// Committed files

// behavior-alpha-14-reviews: `azimuth review record` refuses while a file that the review watches has an uncommitted edit, names the file and writes no record
#[test]
fn an_uncommitted_watched_file_stops_the_round() {
    let repo = payouts();
    repo.append(POLICY, "// not committed\n");
    let text = refused(&repo, APPROVAL, &json!([]));
    assert!(text.contains(POLICY), "{text}");
    repo.commit_all("the edit");
    accept(&repo, APPROVAL, "reviewer-1");
}

// behavior-alpha-14-reviews: `azimuth review record` refuses while the section of the Requirement in `intent.md` has an uncommitted edit
#[test]
fn an_uncommitted_requirement_stops_the_round() {
    let repo = payouts();
    repo.replace(INTENT, "Only a person of finance", "Only one person of finance");
    let text = refused(&repo, APPROVAL, &json!([]));
    assert!(text.contains(INTENT), "{text}");
    repo.commit_all("the edit");
    accept(&repo, APPROVAL, "reviewer-1");
}

// behavior-alpha-14-reviews: An uncommitted edit of a file outside every area that the review watches does not stop the round
#[test]
fn an_uncommitted_unwatched_file_does_not_stop_the_round() {
    // The review of the approval watches nothing in `web`.
    let mut world = World::approval();
    world.areas.push(area("web", true));
    let repo = world.repo();
    repo.append("web/readme.txt", "not committed\n");
    repo.write("web/untracked.txt", "new\n");
    accept(&repo, APPROVAL, "reviewer-1");
    assert_current(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: `azimuth review record` refuses while a file in a watched area that the review does not watch has an uncommitted edit
#[test]
fn an_uncommitted_file_of_a_watched_area_stops_the_round() {
    let repo = payouts();
    repo.append(UNWATCHED, "// not committed\n");
    let text = refused(&repo, APPROVAL, &json!([]));
    assert!(text.contains(UNWATCHED), "{text}");
    repo.commit_all("the edit");
    accept(&repo, APPROVAL, "reviewer-1");
}

// behavior-alpha-14-reviews: `azimuth review record` refuses while a watched file is deleted and the deletion is not committed
#[test]
fn an_uncommitted_deletion_stops_the_round() {
    let repo = payouts();
    repo.remove(POLICY);
    let text = refused(&repo, APPROVAL, &json!([]));
    assert!(text.contains(POLICY), "{text}");
    repo.commit_all("the deletion");
    accept(&repo, APPROVAL, "reviewer-1");
}

// behavior-alpha-14-reviews: `azimuth review record` refuses while a watched area holds a new file that git does not ignore and that is not committed
#[test]
fn an_uncommitted_new_file_stops_the_round() {
    let repo = payouts();
    repo.append(".gitignore", "*.scratch\n");
    repo.commit_all("scratch files are ignored");
    repo.write("src/Ignored.scratch", "// new\n");
    repo.write("src/Untracked.cs", "// new\n");
    let text = refused(&repo, APPROVAL, &json!([]));
    assert!(text.contains("src/Untracked.cs"), "{text}");
    assert!(!text.contains("src/Ignored.scratch"), "{text}");
    repo.commit_all("the new file");
    assert!(repo.path("src/Ignored.scratch").exists());
    accept(&repo, APPROVAL, "reviewer-1");
}

// behavior-alpha-14-reviews: `azimuth review record` refuses while an uncommitted edit removes the marker of a test that the review watches
#[test]
fn an_uncommitted_removal_of_a_marker_stops_the_round() {
    let repo = payouts();
    repo.replace(APPROVE_TESTS, "# Check: finance-approval-is-accepted\n", "");
    let text = refused(&repo, APPROVAL, &json!([]));
    assert!(text.contains(APPROVE_TESTS), "{text}");
    repo.commit_all("the marker is removed");
    accept(&repo, APPROVAL, "reviewer-1");
}

// What status says

// behavior-alpha-14-reviews: A Requirement whose review is required and has no round is owed with the reason `never recorded`
#[test]
fn no_round_is_never_recorded() {
    let repo = payouts();
    assert_owed(&repo, APPROVAL, "never recorded");
    accept(&repo, APPROVAL, "reviewer-1");
    assert_current(&repo, APPROVAL);
    assert_owed(&repo, LISTED, "never recorded");
}

// behavior-alpha-14-reviews: After an accepted round, `azimuth status` shows the review as `current`
#[test]
fn an_accepted_round_is_current() {
    let repo = payouts();
    accept(&repo, APPROVAL, "reviewer-1");
    assert_current(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: A Requirement whose Checks pass and whose required review is current is proven
#[test]
fn passing_checks_and_a_current_review_prove() {
    let repo = payouts();
    repo.run_json(&[], 0);
    accept(&repo, APPROVAL, "reviewer-1");
    let entry = requirement_of(&repo, APPROVAL);
    assert_eq!(entry["state"], "proven", "{entry:#}");
}

// behavior-alpha-14-reviews: A Requirement whose Checks pass and whose required review is owed is not proven
#[test]
fn an_owed_review_proves_nothing() {
    let repo = payouts();
    repo.run_json(&[], 0);
    let entry = requirement_of(&repo, APPROVAL);
    assert_eq!(entry["state"], "incomplete", "{entry:#}");
    assert_owed(&repo, APPROVAL, "never recorded");
    accept(&repo, APPROVAL, "reviewer-1");
    assert_eq!(requirement_of(&repo, APPROVAL)["state"], "proven");
    change(&repo, REALIZATION, "a refused approval is logged", "a refused approval is kept");
    repo.run_json(&[], 0);
    let entry = requirement_of(&repo, APPROVAL);
    assert_stale(&repo, APPROVAL);
    assert_eq!(entry["state"], "incomplete", "{entry:#}");
}

// behavior-alpha-14-reviews: `azimuth status` gives no review the reason `this version records no reviews`
#[test]
fn no_review_is_owed_for_want_of_records() {
    let repo = payouts();
    repo.write("azimuth/patterns/rate-limiting/intent.md", "Term: caller. whoever sends requests\n\n### Requirement: requests-are-rate-limited\nA *caller* may make a limited number of requests.\nReason: one caller must not slow every other caller.\n\n#### Scenario: request-over-the-limit-is-refused\nA *caller* makes one request too many.\n");
    repo.write("azimuth/patterns/rate-limiting/verification.md", "### Requirement: requests-are-rate-limited\nReview: required\n\n#### Scenario: request-over-the-limit-is-refused\nA request beyond the limit of a *caller* is refused.\n");
    repo.commit_all("a pattern");
    accept(&repo, APPROVAL, "reviewer-1");
    let old = "this version records no reviews";
    let status = repo.status_json();
    assert!(!status.to_string().contains(old), "{status:#}");
    assert_owed(&repo, LISTED, "never recorded");
    for args in [vec!["status"], vec!["requirement", "show", LISTED], vec!["requirement", "show", "requests-are-rate-limited"]] {
        let output = repo.azimuth(&args);
        output.expect_status(0);
        assert!(!output.text().contains(old), "{}", output.text());
    }
}

// behavior-alpha-14-reviews: The review of a Requirement with a record has `independence` `not checked`
#[test]
fn a_recorded_review_is_not_checked_for_independence() {
    let repo = approved();
    assert_eq!(review_of(&repo, APPROVAL)["independence"], "not checked");
    edit(&repo, POLICY);
    let review = assert_stale(&repo, APPROVAL);
    assert_eq!(review["independence"], "not checked", "{review:#}");
}

// behavior-alpha-14-reviews: The review of a Requirement with no record has no `independence`
#[test]
fn a_review_with_no_record_has_no_independence() {
    let repo = approved();
    assert_eq!(review_of(&repo, APPROVAL)["independence"], "not checked");
    let review = assert_owed(&repo, LISTED, "never recorded");
    assert!(review.get("independence").is_none(), "{review:#}");
}

// A failing builder

// behavior-alpha-14-reviews: While the graph builder of an area that the review watches fails, `azimuth review record` names the fault, ends with status 2 and writes no record
#[test]
fn a_failing_builder_stops_the_round() {
    let repo = recorded(&World::approval());
    break_the_builder(&repo);
    let structure = repo.azimuth(&["structure", "units"]);
    structure.expect_status(2);
    let fault = structure.stderr.lines().find(|line| line.contains(API_PROFILE)).unwrap_or_else(|| panic!("{}", structure.text()));
    let text = refused(&repo, APPROVAL, &json!([]));
    assert!(text.contains(fault), "{fault:?} is missing from:\n{text}");
}

// A repository that is not read here

/// The payouts workspace with the review of `payouts-are-listed` required, whose entry names a
/// unit of `cli`. The model repository has no `.azimuth/checkouts.toml`, so `payouts-cli` is not read.
fn listing_beside_the_cli() -> Workspace {
    let workspace = Workspace::new();
    workspace.model.write(
        "azimuth/capabilities/payouts/realization.md",
        "### Requirement: payouts-are-listed\nUnit: file api/payouts.txt, in api\nUnit: file cli/main.txt, in cli\n",
    );
    workspace.model.replace(
        "azimuth/capabilities/payouts/verification.md",
        "### Requirement: payouts-are-listed\n",
        "### Requirement: payouts-are-listed\nReview: required\n",
    );
    workspace.model.commit_all("the listing is reviewed");
    workspace
}

// behavior-alpha-14-reviews: When the repository of an area that the review watches is not read here, `azimuth review record` names that repository, ends with status 2 and writes no record
#[test]
fn an_unread_repository_stops_the_round() {
    let workspace = listing_beside_the_cli();
    let text = refused(&workspace.model, "payouts-are-listed", &json!([]));
    assert!(text.contains(&format!("`{CODE_REPOSITORY}`")), "{text}");
    workspace.model.write(CHECKOUTS_FILE, &format!("{CODE_REPOSITORY} = \"../{CODE_REPOSITORY}\"\n"));
    accept(&workspace.model, "payouts-are-listed", "reviewer-1");
}

// behavior-alpha-14-reviews: `azimuth status` shows a recorded review whose builder failed as owed with the reason `builder failed`
#[test]
fn a_recorded_review_with_a_failed_builder_is_owed() {
    let repo = recorded(&World::approval());
    break_the_builder(&repo);
    assert_owed(&repo, APPROVAL, "builder failed");
}

// behavior-alpha-14-reviews: The `detail` of that review names the area
#[test]
fn the_detail_of_a_failed_builder_names_the_area() {
    let repo = recorded(&World::approval());
    break_the_builder(&repo);
    let review = assert_owed(&repo, APPROVAL, "builder failed");
    assert!(review["detail"].as_str().is_some_and(|detail| detail.contains("api")), "{review:#}");
}

// behavior-alpha-14-reviews: A review with no round whose builder failed keeps the reason `never recorded`
#[test]
fn a_failed_builder_leaves_an_unrecorded_review_never_recorded() {
    let repo = recorded(&World::approval());
    break_the_builder(&repo);
    assert_owed(&repo, APPROVAL, "builder failed");
    assert_owed(&repo, LISTING, "never recorded");
}

// behavior-alpha-14-reviews: A recorded review whose builder failed has the reason `builder failed` and not `stale`
#[test]
fn a_failed_builder_goes_before_stale() {
    let repo = recorded(&World::approval());
    edit(&repo, "api/Payouts/ApprovePayout.txt");
    assert_stale(&repo, APPROVAL);
    break_the_builder(&repo);
    assert_owed(&repo, APPROVAL, "builder failed");
}

fn read_the_cli(workspace: &Workspace) {
    workspace.model.write(CHECKOUTS_FILE, &format!("{CODE_REPOSITORY} = \"../{CODE_REPOSITORY}\"\n"));
}

/// The listing with one accepted round, recorded while `payouts-cli` was read and no longer read.
fn recorded_listing_with_the_cli_gone() -> Workspace {
    let workspace = listing_beside_the_cli();
    read_the_cli(&workspace);
    accept(&workspace.model, "payouts-are-listed", "reviewer-1");
    assert_current(&workspace.model, "payouts-are-listed");
    workspace.model.remove(CHECKOUTS_FILE);
    workspace
}

// behavior-alpha-14-reviews: `azimuth status` shows a recorded review that watches an area of a repository not read here as owed with the reason `not read here`
#[test]
fn a_recorded_review_of_an_unread_repository_is_owed() {
    let workspace = recorded_listing_with_the_cli_gone();
    assert_owed(&workspace.model, "payouts-are-listed", "not read here");
}

// behavior-alpha-14-reviews: The `detail` of that review names the repository
#[test]
fn the_detail_of_an_unread_repository_names_it() {
    let workspace = recorded_listing_with_the_cli_gone();
    let review = assert_owed(&workspace.model, "payouts-are-listed", "not read here");
    assert_eq!(review["detail"], format!("{CODE_REPOSITORY} is not read here"), "{review:#}");
}

// behavior-alpha-14-reviews: A review with no round that watches an area of a repository not read here keeps the reason `never recorded`
#[test]
fn an_unread_repository_leaves_an_unrecorded_review_never_recorded() {
    let workspace = listing_beside_the_cli();
    workspace.model.append(
        "azimuth/capabilities/payouts/realization.md",
        "### Requirement: payouts-are-shown\nUnit: file cli/main.txt, in cli\n",
    );
    workspace.model.replace(
        "azimuth/capabilities/payouts/verification.md",
        "### Requirement: payouts-are-shown\n",
        "### Requirement: payouts-are-shown\nReview: required\n",
    );
    workspace.model.commit_all("the showing is reviewed");
    read_the_cli(&workspace);
    accept(&workspace.model, "payouts-are-listed", "reviewer-1");
    workspace.model.remove(CHECKOUTS_FILE);
    assert_owed(&workspace.model, "payouts-are-listed", "not read here");
    assert_owed(&workspace.model, "payouts-are-shown", "never recorded");
}

// behavior-alpha-14-reviews: A recorded review that watches an area of a repository not read here has the reason `not read here` and not `stale`
#[test]
fn an_unread_repository_goes_before_stale() {
    let workspace = listing_beside_the_cli();
    read_the_cli(&workspace);
    accept(&workspace.model, "payouts-are-listed", "reviewer-1");
    edit(&workspace.cli, "cli/main.txt");
    assert_stale(&workspace.model, "payouts-are-listed");
    workspace.model.remove(CHECKOUTS_FILE);
    assert_owed(&workspace.model, "payouts-are-listed", "not read here");
}

// behavior-alpha-14-reviews: `azimuth requirement show` names the reviewer of each recorded round, with its model and effort
#[test]
fn the_page_names_each_reviewer() {
    let repo = payouts();
    let finding = json!([issue(POLICY)]);
    record_agent(&repo, APPROVAL, "reviewer-1", "model-7", "low", &finding).expect_status(0);
    record_agent(&repo, APPROVAL, "reviewer-1", "model-8", "high", &finding).expect_status(0);
    record_agent(&repo, APPROVAL, "reviewer-2", "model-9", "medium", &finding).expect_status(0);
    let shown = repo.azimuth(&["requirement", "show", APPROVAL]);
    shown.expect_status(0);
    line_of(&shown.stdout, &["reviewer-1", "model-7", "low"]);
    line_of(&shown.stdout, &["reviewer-1", "model-8", "high"]);
    line_of(&shown.stdout, &["reviewer-2", "model-9", "medium"]);
}

// Current and stale

// behavior-alpha-14-reviews: An edit of the text of the Requirement makes the review stale
#[test]
fn an_edit_of_the_requirement_is_stale() {
    let repo = approved();
    change(&repo, INTENT, "Only a person of finance approves", "Only two persons of finance approve");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of a Scenario of the Requirement makes the review stale
#[test]
fn an_edit_of_a_scenario_is_stale() {
    let repo = approved();
    change(&repo, INTENT, "A support agent approves a payout.", "A support agent approves a large payout.");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit that only changes spaces at line ends or line endings in the Requirement's text, which leaves its `text-1` digest equal, still makes the review stale
#[test]
fn an_edit_of_spaces_at_line_ends_is_stale() {
    let repo = approved();
    let before = repo.read(INTENT);
    change(&repo, INTENT, "Only a person of finance approves a payout.\n", "Only a person of finance approves a payout.   \n");
    assert_eq!(text_1_digest(&before), text_1_digest(&repo.read(INTENT)));
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of a line of the entry in `realization.md` makes the review stale
#[test]
fn an_edit_of_a_line_of_the_entry_is_stale() {
    let repo = approved();
    // The new expression finds the same line, so only the entry changes.
    change(&repo, REALIZATION, "app\\.Use", "app\\.Us");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of a choice of the entry makes the review stale
#[test]
fn an_edit_of_a_choice_of_the_entry_is_stale() {
    let repo = approved();
    change(&repo, REALIZATION, "An auditor asks for it.", "A regulator asks for it.");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of a choice in the shared part of a capability's `realization.md` makes stale the review of every Requirement under that capability
#[test]
fn a_shared_choice_is_stale_for_every_requirement_under_it() {
    let repo = approved();
    accept(&repo, LISTED, "reviewer-1");
    accept(&repo, REFUNDED, "reviewer-1");
    change(&repo, ABOVE_REALIZATION, "in cents", "in the smallest unit");
    assert_stale(&repo, APPROVAL);
    assert_stale(&repo, LISTED);
    assert_current(&repo, REFUNDED);
}

// behavior-alpha-14-reviews: An edit of the shared part of a capability above makes the review stale
#[test]
fn a_line_in_the_shared_part_above_is_stale() {
    let repo = approved();
    repo.append(ABOVE_REALIZATION, "  Rejected: a decimal type, it rounds.\n");
    repo.commit_all("a rejected alternative");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of a file of the owned code makes the review stale
#[test]
fn an_edit_of_owned_code_is_stale() {
    let repo = approved();
    edit(&repo, POLICY);
    assert_stale(&repo, APPROVAL);
    let repo = recorded(&World::approval());
    edit(&repo, "api/Payouts/ApprovePayout.txt");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: A unit that joins the owned code makes the review stale
#[test]
fn a_joining_unit_is_stale() {
    let mut world = World::approval();
    let repo = recorded(&world);
    world.unit("api", "policy:ApprovalPolicy");
    world.refer("api", "slice:ApprovePayout", "policy:ApprovalPolicy");
    world.write_graphs(&repo);
    repo.commit_all("the slice asks a policy");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: A new unit of the kind that a `Kind:` line names makes the review stale
#[test]
fn a_new_unit_of_the_kind_is_stale() {
    let (mut world, repo) = every_slice_recorded();
    assert_current(&repo, APPROVAL);
    world.unit("api", "slice:CancelPayout");
    world.write_graphs(&repo);
    repo.commit_all("a slice that cancels a payout");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of a Scenario of a mechanism that a `Mechanism:` line names makes the review stale
#[test]
fn a_scenario_of_a_mechanism_is_stale() {
    let repo = approved();
    change(&repo, CACHE_INTENT, "The limit is seen.", "The limit is seen within a minute.");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of a file of a mechanism's code leaves stale no review of a Requirement that names the mechanism
#[test]
fn the_code_of_a_mechanism_is_not_watched_by_its_user() {
    let repo = approved();
    accept(&repo, CACHED, "reviewer-1");
    edit(&repo, CACHE_CODE);
    assert_stale(&repo, CACHED);
    assert_current(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: A unit that starts to use the resource of a `Resource:` line makes the review stale
#[test]
fn a_new_user_of_a_resource_is_stale() {
    let (mut world, repo) = resource();
    world.edge("api", "policy:LimitsFlag", "setting", "Payouts:Limits", "uses");
    world.write_graphs(&repo);
    assert_stale(&repo, APPROVAL);
}

fn resource() -> (World, Repo) {
    let mut world = World::approval();
    for spec in ["policy:LimitsReader", "policy:LimitsFlag"] {
        world.unit("api", spec);
    }
    world.edge("api", "policy:LimitsReader", "setting", "Payouts:Limits", "uses");
    world.root("Resource: setting Payouts:Limits, in api");
    let repo = recorded(&world);
    (world, repo)
}

// behavior-alpha-14-reviews: An edit inside a unit that already uses the resource keeps the review current
#[test]
fn an_edit_inside_a_user_of_a_resource_keeps_current() {
    let (_, repo) = resource();
    edit(&repo, "api/Policies/LimitsReader.txt");
    assert_current(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: A new file that a text search matches makes the review stale
#[test]
fn a_new_match_of_a_text_search_is_stale() {
    let repo = approved();
    repo.write("docs/imports.txt", "an import calls ApprovePayout\n");
    repo.commit_all("a second mention");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of a file that a text search already matched, after which it still matches, keeps the review current
#[test]
fn an_edit_of_a_matched_file_keeps_current() {
    let repo = approved();
    repo.append(NOTES, "a second line about ApprovePayout\n");
    repo.commit_all("more notes");
    assert_current(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of a line that a lines search matches makes the review stale
#[test]
fn an_edit_of_a_matched_line_is_stale() {
    let repo = approved();
    change(&repo, PROGRAM, "app.UseAuthentication();", "app.UseAnonymous();");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of another line of a file that a lines search reads keeps the review current
#[test]
fn an_edit_of_another_line_keeps_current() {
    let repo = approved();
    change(&repo, PROGRAM, "app.Run();", "app.Run(); // serves");
    assert_current(&repo, APPROVAL);
}

/// A recorded review of a fact search over two steps of the pipeline.
fn fact_search() -> (World, Repo) {
    let mut world = World::approval();
    world.unit("api", "start-up:Program");
    world.area("api").further = "\n[[fact]]\nname = \"pipeline_step\"\nselect = [{ call = { method = [\"Use\"] } }]\ncolumns = { step = \"argument_text:0\", position = \"argument_text:1\" }\n".to_string();
    world.fact("api", "pipeline_step", "start-up:Program", 4, json!({ "step": "UseRoleCheck", "position": "first" }));
    world.fact("api", "pipeline_step", "start-up:Program", 5, json!({ "step": "UseEndpoints", "position": "second" }));
    world.root("Search: fact pipeline_step");
    let repo = recorded(&world);
    (world, repo)
}

// behavior-alpha-14-reviews: A row of a graph search that changes a column makes the review stale
#[test]
fn a_changed_column_is_stale() {
    let (mut world, repo) = fact_search();
    world.area("api").facts.get_mut("pipeline_step").expect("the rows")[0]["columns"]["position"] = json!("third");
    world.write_graphs(&repo);
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: A row of a graph search that only moves to another line keeps the review current
#[test]
fn a_moved_row_keeps_current() {
    let (mut world, repo) = fact_search();
    world.area("api").facts.get_mut("pipeline_step").expect("the rows")[0]["line"] = json!(8);
    world.write_graphs(&repo);
    assert_current(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of a marked test file of a Check of the Requirement makes the review stale
#[test]
fn an_edit_of_a_marked_test_is_stale() {
    let repo = approved();
    repo.append(APPROVE_TESTS, "# an edit\n");
    repo.commit_all("an edit of a test");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of apparatus with `measuring = true` that the Checks' tests reach makes the review stale
#[test]
fn an_edit_of_measuring_apparatus_is_stale() {
    let repo = recorded(&apparatus());
    edit(&repo, "api/stand_ins/MailStandIn.txt");
    assert_current(&repo, APPROVAL);
    edit(&repo, "api/stand_ins/BankStandIn.txt");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of the claim of a Check of the Requirement makes the review stale
#[test]
fn an_edit_of_a_claim_is_stale() {
    let repo = approved();
    change(&repo, VERIFICATION, "reads it approved.", "reads it approved by name.");
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of a `Suite:`, `Reuse:` or `Focus:` line of the Requirement's section makes the review stale
#[test]
fn an_edit_of_a_declaration_line_is_stale() {
    let repo = payouts();
    repo.add_text_suite("more-tests", "");
    repo.replace(PROJECT_FILE, "name = \"more-tests\"\n", "name = \"more-tests\"\nabout = \"The API again.\"\n");
    repo.write("suites/more-tests/readme.txt", "no test yet\n");
    repo.commit_all("a second suite");
    accept(&repo, APPROVAL, "reviewer-1");
    let original = repo.read(VERIFICATION);
    let claim = "  Through the API, finance approves";
    for (from, to) in [
        (format!("  Suite: api-tests\n{claim}"), format!("  Suite: more-tests\n{claim}")),
        (claim.to_string(), format!("  Reuse: never, the approval reads today's date\n{claim}")),
        ("Review: required\n".to_string(), format!("Review: required\nFocus: {FOCUS}\n")),
    ] {
        assert_current(&repo, APPROVAL);
        change(&repo, VERIFICATION, &from, &to);
        assert_stale(&repo, APPROVAL);
        repo.write(VERIFICATION, &original);
        repo.commit_all("back");
    }
}

// behavior-alpha-14-reviews: An edit of a file that the review does not watch keeps the review current, also when the reviewer opened it
#[test]
fn an_edit_of_an_unwatched_file_keeps_current() {
    let repo = approved();
    // The reviewer may have opened the money type, which no record can tell apart.
    edit(&repo, UNWATCHED);
    assert_current(&repo, APPROVAL);
    edit(&repo, "docs/other.txt");
    assert_current(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of the `author_guide` or the `reviewer_guide` of a rule keeps every review current
#[test]
fn an_edit_of_a_guide_keeps_every_review_current() {
    let repo = recorded(&ruled());
    accept(&repo, LISTING, "reviewer-1");
    change(&repo, API_PROFILE, "Guide the author of one-operation-per-slice.", "Write one operation.");
    change(&repo, API_PROFILE, SLICE_GUIDE, "Does the slice do exactly one thing?");
    assert_current(&repo, APPROVAL);
    assert_current(&repo, LISTING);
}

// behavior-alpha-14-reviews: A revert of an edit makes a stale review current again
#[test]
fn a_revert_makes_the_review_current_again() {
    let repo = approved();
    edit(&repo, POLICY);
    assert_stale(&repo, APPROVAL);
    repo.git(&["revert", "--no-edit", "HEAD"]);
    assert_current(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: A stale review whose Check has failed on these inputs has the reason `stale, Checks failing`
#[test]
fn a_stale_review_with_a_failed_check_says_so() {
    let repo = approved();
    edit(&repo, POLICY);
    let failing = [("TEXT_ADAPTER_FAIL", "refuse.support-approval-is-refused")];
    repo.azimuth_with_env(&["run"], &failing).expect_status(1);
    assert_owed(&repo, APPROVAL, "stale, Checks failing");
}

// behavior-alpha-14-reviews: A stale review whose Checks have not failed on these inputs has the reason `stale`
#[test]
fn a_stale_review_without_a_failure_on_these_inputs_is_stale() {
    let repo = approved();
    let failing = [("TEXT_ADAPTER_FAIL", "refuse.support-approval-is-refused")];
    repo.azimuth_with_env(&["run"], &failing).expect_status(1);
    // The failure was on other inputs.
    edit(&repo, POLICY);
    assert_stale(&repo, APPROVAL);
    repo.run_json(&[], 0);
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: The `detail` of a stale review names the part that changed
#[test]
fn the_detail_names_the_changed_part() {
    let repo = approved();
    let detail = |repo: &Repo| assert_stale(repo, APPROVAL)["detail"].as_str().unwrap_or_default().to_string();
    edit(&repo, APPROVE_TESTS);
    let found = detail(&repo);
    assert!(found.contains("tests") && !found.contains("entry"), "{found:?}");
    repo.git(&["revert", "--no-edit", "HEAD"]);
    change(&repo, REALIZATION, "An auditor asks for it.", "A regulator asks for it.");
    let found = detail(&repo);
    assert!(found.contains("entry") && !found.contains("tests"), "{found:?}");
}

// behavior-alpha-14-reviews: A Check that fails while no watched file changed leaves the review current
#[test]
fn a_failing_check_alone_keeps_current() {
    let repo = approved();
    let failing = [("TEXT_ADAPTER_FAIL", "refuse.support-approval-is-refused")];
    repo.azimuth_with_env(&["run"], &failing).expect_status(1);
    assert_current(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: An edit of a watched file makes the review stale while every Check of the Requirement still passes
#[test]
fn passing_checks_do_not_keep_an_edited_review_current() {
    let repo = approved();
    edit(&repo, POLICY);
    repo.run_json(&[], 0);
    let entry = requirement_of(&repo, APPROVAL);
    for scenario in entry["scenarios"].as_array().expect("scenarios") {
        for check in scenario["checks"].as_array().expect("checks") {
            assert_eq!(check["state"], "kept", "{entry:#}");
        }
    }
    assert_stale(&repo, APPROVAL);
}

// behavior-alpha-14-reviews: A round in another worktree of the same commit counts after `azimuth sync`, and the review there is current
#[test]
fn a_round_of_another_worktree_counts_after_sync() {
    let repo = payouts();
    let other = repo.worktree_beside("payouts-second", "second");
    let store = repo.store();
    std::fs::create_dir_all(&store).expect("the store");
    make_unwritable(&store);
    let output = record(&other, APPROVAL, "reviewer-1", &json!([]));
    set_mode(&store, 0o755);
    output.expect_status(0);
    assert_owed(&repo, APPROVAL, "never recorded");
    other.azimuth(&["sync"]).expect_status(0);
    assert_current(&repo, APPROVAL);
}
