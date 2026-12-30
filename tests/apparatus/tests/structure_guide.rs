//! The behaviors of step 14 of docs/increments/alpha-14-structure.md: `azimuth structure guide`.
//! The example is the sample's library desk, and the payouts workspace where one repository needs
//! two structure profiles.
//!
//! The design leaves the layout of the guide open. The tests read it this way. The kinds come
//! before the rules. The rules of a group follow a heading line of at most six words, which holds
//! `kind`, `role` or `folder` with the name, or `whole area`. What a rule prints starts on the line
//! with its id and ends before the next rule id or heading. A `says` and an `author_guide` are
//! printed unwrapped.
//!
//! The structure profiles name a graph builder that does not exist, so a guide that started one
//! would fail.

use azimuth_tests::*;

const PROFILE: &str = "azimuth/structure/desk.toml";
const FIRST_CONCERN: &str = "azimuth/structure/returns.toml";
const SECOND_CONCERN: &str = "azimuth/structure/holds.toml";
const COMPONENT: &str = "\n[[component]]\nname = \"desk\"\nareas = [\"all\"]\n";
const MOUNTS: &str = "mounts = [\".\"]\n";
const BUILDER: &str = "[builder]\ncommand = \"no-such-graph-builder\"\n";
const FOLDER: &str = "desk/returns";

const KINDS: [(&str, &str); 8] = [
    ("loan-slice", "operation"),
    ("fee-helper", "shared"),
    ("loan-policy", "private"),
    ("request-log", "global"),
    ("desk-wiring", "setup"),
    ("loan-spec", "test"),
    ("loan-builder", "apparatus"),
    ("leaflet", "other"),
];
const CONCERN_KIND: &str = "hold-slice";
const ROLE_NAMES: [&str; 8] = ["operation", "shared", "private", "global", "setup", "test", "apparatus", "other"];
const CODE_ROLES: [&str; 5] = ["operation", "shared", "private", "global", "setup"];

const OPERATION_RULE: &str = "only-tests-apparatus-and-global-units-reference-an-operation";
const SEPARATE_FILES_RULE: &str = "code-and-tests-stand-in-separate-files";
const EVERY_FILE_RULE: &str = "a-kind-claims-every-file";
const REACHED_CODE_RULE: &str = "code-is-reached-or-loaded";
const REACHED_APPARATUS_RULE: &str = "apparatus-is-reached-or-loaded";
const MARKED_TEST_RULE: &str = "a-marked-test-stands-in-a-test-unit";
const OFFERS_RULE: &str = "an-area-of-no-component-offers-nothing";
const REFERENCES_RULE: &str = "code-references-only-its-own-component-and-libraries";
const CORE_RULES: [&str; 7] = [
    OPERATION_RULE,
    SEPARATE_FILES_RULE,
    EVERY_FILE_RULE,
    REACHED_CODE_RULE,
    REACHED_APPARATUS_RULE,
    MARKED_TEST_RULE,
    REFERENCES_RULE,
];

/// Each core rule with its `says` and its `author_guide`, as the table of the core rules in the
/// design gives them.
const CORE_TEXTS: [(&str, &str, &str); 7] = [
    (
        OPERATION_RULE,
        "Only tests, apparatus and global units reference an operation.",
        "Do not call another operation. Move what both need into shared code.",
    ),
    (
        SEPARATE_FILES_RULE,
        "A file holds no units of a code role together with units of the role test or apparatus.",
        "Write tests and test helpers in files of their own. In Rust, write `#[cfg(test)] mod tests;` and put the tests in `tests.rs` in the folder of the module.",
    ),
    (
        EVERY_FILE_RULE,
        "A kind claims every file that the graph builder reads in a managed folder.",
        "Put a new file where a kind of this area matches it. When no kind fits, ask for a new kind before you write the file.",
    ),
    (
        REACHED_CODE_RULE,
        "Unreached code is a finding.",
        "Reference new code from the code that uses it, or delete it. Code that a suite loads by path needs a `loads` entry on that suite.",
    ),
    (
        REACHED_APPARATUS_RULE,
        "Apparatus that nothing reaches and no suite loads is a finding.",
        "Delete test helpers that no test uses. A helper that a runner loads by path needs a `loads` entry on its suite.",
    ),
    (
        MARKED_TEST_RULE,
        "A marked test stands in a unit of the role test.",
        "Put a marker only on a test, in a file that a kind of the role test claims.",
    ),
    (
        REFERENCES_RULE,
        "Code references only areas of its own component and library areas.",
        "Call another component over a link. Put code that several components use into a library area, which no component lists, and keep that code free of references to any component.",
    ),
];

const WHOLE_AREA: &str = "whole area";

fn kind(name: &str, role: &str, matched: &str) -> String {
    format!("\n[[kind]]\nname = \"{name}\"\nrole = \"{role}\"\nmatch = {matched}\nunit_name = \"{{Name}}\"\n")
}

fn path_match(name: &str) -> String {
    format!("{{ path = \"desk/{name}/{{Name}}.txt\" }}")
}

fn all_kinds() -> String {
    KINDS.iter().map(|(name, role)| kind(name, role, &path_match(name))).collect()
}

/// A rule that the core evaluates. `more` holds its further keys.
fn rule(id: &str, says: &str, more: &str) -> String {
    format!(
        "\n[[rule]]\nid = \"{id}\"\nsays = \"{says}\"\nforbidden = {{ reference = {{ from = {{ role = \"shared\" }}, to = {{ role = \"private\" }} }} }}\n{more}"
    )
}

fn applies_to(value: &str) -> String {
    format!("applies_to = {value}\n")
}

fn author_guide(text: &str) -> String {
    format!("author_guide = \"{text}\"\n")
}

/// A structure profile with a kind of every role and these rules.
fn desk_profile(rules: &str) -> String {
    format!("managed = [\"{FOLDER}\"]\n\n{BUILDER}{}{rules}", all_kinds())
}

/// The sample with the component `desk`, whose area has the structure profile and these further
/// files, committed.
fn desk_with_files(profile: &str, files: &[(&str, &str)]) -> Repo {
    let repo = Repo::sample();
    repo.append(PROJECT_FILE, COMPONENT);
    repo.write(PROFILE, profile);
    for (path, text) in files {
        repo.write(path, text);
    }
    repo.replace(REPOSITORY_FILE, MOUNTS, &format!("{MOUNTS}profile = \"{PROFILE}\"\n"));
    repo.commit_all("a structure profile for the desk");
    repo
}

/// The model repository of the payouts workspace with the areas `api` and `worker`, each with a
/// component and the structure profile `azimuth/structure/<area>.toml`.
fn two_profiles(api: &str, worker: &str) -> Workspace {
    let workspace = Workspace::new();
    let model = &workspace.model;
    model.append(
        PROJECT_FILE,
        &format!("\n[[area]]\nname = \"worker\"\nrepository = \"{MODEL_REPOSITORY}\"\n\n[[component]]\nname = \"api\"\nareas = [\"api\"]\n\n[[component]]\nname = \"worker\"\nareas = [\"worker\"]\n"),
    );
    workspace.mount_in_model(&[("api", &["api", "suites"]), ("worker", &["worker"])]);
    for (area, mounts) in [("api", "mounts = [\"api\", \"suites\"]\n"), ("worker", "mounts = [\"worker\"]\n")] {
        model.replace(REPOSITORY_FILE, mounts, &format!("{mounts}profile = \"azimuth/structure/{area}.toml\"\n"));
    }
    model.write("worker/worker.txt", "the payouts worker\n");
    model.write("azimuth/structure/api.toml", api);
    model.write("azimuth/structure/worker.toml", worker);
    model.commit_all("the structure profiles of api and worker");
    workspace
}

fn api_profile() -> String {
    format!(
        "{BUILDER}{}{}",
        kind("payout-slice", "operation", "{ path = \"api/{Name}.cs\" }"),
        rule("one-payout-per-file", "A file of the api holds one payout.", &author_guide("Write each payout operation in its own file.")),
    )
}

fn worker_profile() -> String {
    format!(
        "{BUILDER}{}{}",
        kind("settlement-job", "operation", "{ path = \"worker/{Name}.cs\" }"),
        rule("one-job-per-file", "A file of the worker holds one job.", &author_guide("Write each settlement job in its own file.")),
    )
}

fn guide(repo: &Repo, areas: &[&str]) -> Guide {
    let mut args = vec!["structure", "guide"];
    args.extend_from_slice(areas);
    let output = repo.azimuth(&args);
    output.expect_status(0);
    Guide { text: output.stdout.clone() }
}

fn desk_guide(rules: &str) -> Guide {
    guide(&desk_with_files(&desk_profile(rules), &[]), &["all"])
}

/// The words of a line without the marks a heading may put around a name.
fn words(line: &str) -> Vec<String> {
    line.split_whitespace()
        .map(|word| word.trim_matches(|c: char| "#*`'\"():,;[]=".contains(c)).trim_end_matches('/').to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

/// The group that a line heads, if it is a heading.
fn heading(line: &str) -> Option<String> {
    let words = words(line);
    if words.len() > 6 || line.trim_end().ends_with('.') || CORE_RULES.iter().any(|id| line.contains(id)) {
        return None;
    }
    if words.windows(2).any(|pair| pair[0] == "whole" && pair[1] == "area") {
        return Some(WHOLE_AREA.to_string());
    }
    let has = |word: &str| words.iter().any(|one| one == word);
    let kinds = KINDS.iter().map(|(name, _)| *name).chain([CONCERN_KIND, "payout-slice", "settlement-job"]);
    if has("folder") && has(FOLDER) {
        return Some(format!("folder {FOLDER}"));
    }
    if has("kind") {
        if let Some(name) = kinds.into_iter().find(|name| has(name)) {
            return Some(format!("kind {name}"));
        }
    }
    if has("role") {
        if let Some(role) = ROLE_NAMES.into_iter().find(|role| has(role)) {
            return Some(format!("role {role}"));
        }
    }
    None
}

struct Guide {
    text: String,
}

impl Guide {
    fn lines(&self) -> Vec<&str> {
        self.text.lines().collect()
    }

    fn expect(&self, words: &str) {
        assert!(self.text.contains(words), "the guide lacks {words:?}:\n{}", self.text);
    }

    fn expect_none(&self, words: &str) {
        assert!(!self.text.contains(words), "the guide holds {words:?}:\n{}", self.text);
    }

    fn places_of(&self, id: &str) -> Vec<usize> {
        let places: Vec<usize> = self.lines().iter().enumerate().filter(|(_, line)| line.contains(id)).map(|(index, _)| index).collect();
        assert!(!places.is_empty(), "the guide does not print the rule {id}:\n{}", self.text);
        places
    }

    /// The groups in which the rule stands.
    fn groups_of(&self, id: &str) -> std::collections::BTreeSet<String> {
        let lines = self.lines();
        self.places_of(id)
            .into_iter()
            .map(|place| {
                lines[..place]
                    .iter()
                    .rev()
                    .find_map(|line| heading(line))
                    .unwrap_or_else(|| panic!("no heading of a group stands above the rule {id}:\n{}", self.text))
            })
            .collect()
    }

    fn expect_groups(&self, id: &str, groups: &[&str]) {
        let expected: std::collections::BTreeSet<String> = groups.iter().map(|group| group.to_string()).collect();
        assert_eq!(self.groups_of(id), expected, "the groups of {id}:\n{}", self.text);
    }

    /// The ids among these that stand in the group, in the order of their lines.
    fn order_in(&self, group: &str, ids: &[&str]) -> Vec<String> {
        let lines = self.lines();
        let mut current = None;
        let mut found = Vec::new();
        for line in &lines {
            if let Some(next) = heading(line) {
                current = Some(next);
            }
            if current.as_deref() == Some(group) {
                if let Some(id) = ids.iter().find(|id| line.contains(**id)) {
                    found.push(id.to_string());
                }
            }
        }
        found
    }

    /// What the guide prints of one rule, at its first place. `others` are the ids of the rules of
    /// the structure profile.
    fn rule_block(&self, id: &str, others: &[&str]) -> String {
        let lines = self.lines();
        let start = self.places_of(id)[0];
        let end = lines[start + 1..]
            .iter()
            .position(|line| {
                heading(line).is_some() || CORE_RULES.iter().chain(others).any(|other| *other != id && line.contains(other))
            })
            .map_or(lines.len(), |offset| start + 1 + offset);
        lines[start..end].join("\n")
    }

    /// What the guide prints of one kind, before the first rule. `next` are the other kinds.
    fn kind_block(&self, name: &str) -> String {
        let lines = self.lines();
        let kinds: Vec<&str> = KINDS.iter().map(|(kind, _)| *kind).chain([CONCERN_KIND]).collect();
        let start = lines
            .iter()
            .position(|line| line.contains(name))
            .unwrap_or_else(|| panic!("the guide does not list the kind {name}:\n{}", self.text));
        let end = lines[start + 1..]
            .iter()
            .position(|line| kinds.iter().any(|other| *other != name && line.contains(other)))
            .map_or(lines.len(), |offset| start + 1 + offset);
        lines[start..end].join("\n")
    }
}

// The command and the areas it names

// behavior-alpha-14-structure: `azimuth structure guide <area>` prints the kinds and the rules of the structure profile of that area
#[test]
fn the_guide_of_an_area_prints_its_kinds_and_rules() {
    let guide = desk_guide(&rule("desk-units-stand-alone", "A desk unit does not use another desk unit.", ""));
    for (name, _) in KINDS {
        guide.expect(name);
    }
    guide.expect("desk-units-stand-alone");
    guide.expect("A desk unit does not use another desk unit.");
}

// behavior-alpha-14-structure: With several areas `azimuth structure guide` prints the kinds and the rules of each
#[test]
fn the_guide_of_several_areas_prints_each() {
    let workspace = two_profiles(&api_profile(), &worker_profile());
    let guide = guide(&workspace.model, &["api", "worker"]);
    for words in [
        "payout-slice",
        "api/{Name}.cs",
        "one-payout-per-file",
        "A file of the api holds one payout.",
        "settlement-job",
        "worker/{Name}.cs",
        "one-job-per-file",
        "A file of the worker holds one job.",
    ] {
        guide.expect(words);
    }
}

// behavior-alpha-14-structure: It prints nothing from the structure profile of an area that it was not given
#[test]
fn the_guide_prints_nothing_of_an_area_it_was_not_given() {
    let workspace = two_profiles(&api_profile(), &worker_profile());
    let guide = guide(&workspace.model, &["api"]);
    guide.expect("payout-slice");
    guide.expect("one-payout-per-file");
    for words in [
        "settlement-job",
        "worker/{Name}.cs",
        "one-job-per-file",
        "A file of the worker holds one job.",
        "Write each settlement job in its own file.",
    ] {
        guide.expect_none(words);
    }
}

// Concern files

fn joined_desk() -> Repo {
    let profile = format!(
        "include = [\"{FIRST_CONCERN}\", \"{SECOND_CONCERN}\"]\n{}",
        desk_profile(&format!(
            "{}{}",
            rule("desk-zebra-rule", "A desk unit is small.", ""),
            rule("desk-apple-rule", "A desk unit is named for its action.", ""),
        ))
    );
    let returns = rule("returns-own-rule", "A return is recorded once.", "");
    let holds = format!(
        "{}{}",
        kind(CONCERN_KIND, "operation", "{ path = \"desk/shelf/{Name}.txt\" }"),
        rule("holds-own-rule", "A hold ends on a date.", ""),
    );
    desk_with_files(&profile, &[(FIRST_CONCERN, &returns), (SECOND_CONCERN, &holds)])
}

const JOINED_RULES: [&str; 4] = ["desk-zebra-rule", "desk-apple-rule", "returns-own-rule", "holds-own-rule"];

// behavior-alpha-14-structure: It lists the kinds and the rules of the concern files with those of the structure profile
#[test]
fn the_guide_lists_the_kinds_and_rules_of_concern_files() {
    let guide = guide(&joined_desk(), &["all"]);
    guide.expect("loan-slice");
    guide.expect(CONCERN_KIND);
    guide.expect("desk/shelf/{Name}.txt");
    for id in JOINED_RULES {
        guide.expect(id);
    }
    guide.expect("A return is recorded once.");
    guide.expect("A hold ends on a date.");
}

// behavior-alpha-14-structure: It names the concern file of a rule that stands in one
#[test]
fn the_guide_names_the_concern_file_of_a_rule() {
    let guide = guide(&joined_desk(), &["all"]);
    for (id, file, other) in [
        ("returns-own-rule", FIRST_CONCERN, SECOND_CONCERN),
        ("holds-own-rule", SECOND_CONCERN, FIRST_CONCERN),
    ] {
        let block = guide.rule_block(id, &JOINED_RULES);
        assert!(block.contains(file), "{id} does not name {file}:\n{}", guide.text);
        assert!(!block.contains(other), "{id} names {other}:\n{}", guide.text);
    }
    for id in ["desk-zebra-rule", "desk-apple-rule"] {
        let block = guide.rule_block(id, &JOINED_RULES);
        assert!(!block.contains(FIRST_CONCERN) && !block.contains(SECOND_CONCERN), "{id} names a concern file:\n{}", guide.text);
    }
}

// behavior-alpha-14-structure: Within a group the rules of the structure profile stand before those of its concern files, which follow the order of `include`
#[test]
fn the_rules_of_the_profile_stand_before_those_of_its_concern_files() {
    let guide = guide(&joined_desk(), &["all"]);
    assert_eq!(guide.order_in(WHOLE_AREA, &JOINED_RULES), JOINED_RULES, "{}", guide.text);
}

// Kinds

// behavior-alpha-14-structure: It lists each kind with its role
#[test]
fn the_guide_lists_each_kind_with_its_role() {
    let guide = desk_guide("");
    // The last kind is left out, because the first heading of the rules may follow its lines.
    for (name, role) in &KINDS[..KINDS.len() - 1] {
        let block = guide.kind_block(name);
        assert!(words(&block.replace('\n', " ")).iter().any(|word| word == role), "{name} lacks the role {role}:\n{}", guide.text);
    }
    guide.expect("leaflet");
}

// behavior-alpha-14-structure: It lists the path patterns of a kind that matches by path
#[test]
fn the_guide_lists_the_path_patterns_of_a_kind() {
    let kinds = format!(
        "{}{}",
        kind("loan-slice", "operation", "{ path = [\"desk/loans/{Name}.txt\", \"desk/renewals/{Name}.txt\"] }"),
        kind("fee-helper", "shared", "{ path = \"desk/fees/{Name}.txt\" }"),
    );
    let guide = guide(&desk_with_files(&format!("{BUILDER}{kinds}"), &[]), &["all"]);
    let block = guide.kind_block("loan-slice");
    for pattern in ["desk/loans/{Name}.txt", "desk/renewals/{Name}.txt"] {
        assert!(block.contains(pattern), "loan-slice lacks {pattern}:\n{}", guide.text);
    }
    assert!(!block.contains("by code"), "{}", guide.text);
    guide.expect("desk/fees/{Name}.txt");
}

// behavior-alpha-14-structure: It says of a kind that matches by code that it is matched by code
#[test]
fn the_guide_says_that_a_kind_is_matched_by_code() {
    let kinds = format!(
        "{}{}{}",
        kind("loan-slice", "operation", "{ implements = \"Desk.IEndpoint\" }"),
        kind("fee-helper", "shared", "{ any_type = true }"),
        kind("leaflet", "other", "{ path = \"desk/leaflets/{Name}.txt\" }"),
    );
    let guide = guide(&desk_with_files(&format!("{BUILDER}{kinds}"), &[]), &["all"]);
    for name in ["loan-slice", "fee-helper"] {
        let block = guide.kind_block(name);
        assert!(block.contains("by code"), "{name} is not said to be matched by code:\n{}", guide.text);
    }
}

// What a rule prints

// behavior-alpha-14-structure: It prints a rule that has no `author_guide`
// behavior-alpha-14-structure: It prints each rule with its id
// behavior-alpha-14-structure: It prints each rule with its `says`
// behavior-alpha-14-structure: It prints the `author_guide` of a rule that has one
#[test]
fn the_guide_prints_each_rule_with_its_id_says_and_guide() {
    let ids = ["loans-have-one-unit", "returns-are-recorded"];
    let guide = desk_guide(&format!(
        "{}{}",
        rule(ids[0], "A loan has one unit.", &author_guide("Write each loan in its own file.")),
        rule(ids[1], "A return is recorded.", ""),
    ));
    let guided = guide.rule_block(ids[0], &ids);
    assert!(guided.contains("A loan has one unit."), "{}", guide.text);
    assert!(guided.contains("Write each loan in its own file."), "{}", guide.text);
    let bare = guide.rule_block(ids[1], &ids);
    assert!(bare.contains("A return is recorded."), "{}", guide.text);
}

// behavior-alpha-14-structure: It does not print the `reviewer_guide` of a rule
#[test]
fn the_guide_does_not_print_a_reviewer_guide() {
    let checked = rule(
        "loans-have-one-unit",
        "A loan has one unit.",
        "reviewer_guide = \"Does the loan do one operation?\"\n",
    );
    let judged = "\n[[rule]]\nid = \"named-for-the-action\"\nsays = \"A slice is named for its action.\"\nlevel = \"review\"\nauthor_guide = \"Name the slice for what the caller does.\"\nreviewer_guide = \"Would the caller recognize the name?\"\n";
    let guide = desk_guide(&format!("{checked}{judged}"));
    guide.expect("loans-have-one-unit");
    guide.expect("named-for-the-action");
    guide.expect_none("Does the loan do one operation?");
    guide.expect_none("Would the caller recognize the name?");
}

// behavior-alpha-14-structure: A rule with `level = "review"` is printed with its `author_guide`
#[test]
fn a_review_rule_is_printed_with_its_author_guide() {
    let judged = "\n[[rule]]\nid = \"named-for-the-action\"\nsays = \"A slice is named for its action.\"\nlevel = \"review\"\nauthor_guide = \"Name the slice for what the caller does.\"\nreviewer_guide = \"Would the caller recognize the name?\"\n";
    let guide = desk_guide(judged);
    let block = guide.rule_block("named-for-the-action", &["named-for-the-action"]);
    assert!(block.contains("A slice is named for its action."), "{}", guide.text);
    assert!(block.contains("Name the slice for what the caller does."), "{}", guide.text);
}

// Groups

// behavior-alpha-14-structure: The rules stand in groups for each kind, each role, each folder and the whole area
// behavior-alpha-14-structure: A rule whose `applies_to` names a kind stands in the group of that kind
// behavior-alpha-14-structure: A rule whose `applies_to` names a role stands in the group of that role
// behavior-alpha-14-structure: A rule whose `applies_to` names a folder stands in the group of that folder
// behavior-alpha-14-structure: A rule with no `applies_to` stands in the group of the whole area
#[test]
fn a_rule_stands_in_the_groups_that_it_names() {
    let rules = format!(
        "{}{}{}{}{}",
        rule("about-loan-slices", "Loans are small.", &applies_to("{ kind = \"loan-slice\" }")),
        rule("about-shared-code", "Shared code is stable.", &applies_to("{ role = \"shared\" }")),
        rule("about-returns", "Returns are dated.", &applies_to(&format!("{{ folder = \"{FOLDER}\" }}"))),
        rule("about-everything", "Names are words.", ""),
        rule("about-two-places", "Fees are whole numbers.", &applies_to("{ kind = [\"loan-slice\", \"fee-helper\"], role = \"private\" }")),
    );
    let guide = desk_guide(&rules);
    guide.expect_groups("about-loan-slices", &["kind loan-slice"]);
    guide.expect_groups("about-shared-code", &["role shared"]);
    guide.expect_groups("about-returns", &[&format!("folder {FOLDER}")]);
    guide.expect_groups("about-everything", &[WHOLE_AREA]);
    guide.expect_groups("about-two-places", &["kind loan-slice", "kind fee-helper", "role private"]);
}

// behavior-alpha-14-structure: Within a group the rules stand in the order of the structure profile
#[test]
fn the_rules_of_a_group_keep_the_order_of_the_profile() {
    let ids = ["zebra-comes-first", "mango-comes-second", "apple-comes-third"];
    let in_kind = ["walnut-comes-first", "cherry-comes-second"];
    let rules = format!(
        "{}{}{}{}{}",
        rule(ids[0], "Names are words.", ""),
        rule(in_kind[0], "Loans are small.", &applies_to("{ kind = \"loan-slice\" }")),
        rule(ids[1], "Files are small.", ""),
        rule(in_kind[1], "Loans are dated.", &applies_to("{ kind = \"loan-slice\" }")),
        rule(ids[2], "Folders are few.", ""),
    );
    let guide = desk_guide(&rules);
    assert_eq!(guide.order_in(WHOLE_AREA, &ids), ids, "{}", guide.text);
    assert_eq!(guide.order_in("kind loan-slice", &in_kind), in_kind, "{}", guide.text);
}

// The core rules

// behavior-alpha-14-structure: The core rule that only tests, apparatus and global units reference an operation stands in the group of the role operation
#[test]
fn the_rule_on_operations_stands_with_the_operations() {
    let guide = desk_guide("");
    guide.expect_groups(OPERATION_RULE, &["role operation", "role setup", "role shared", "role private"]);
}

// behavior-alpha-14-structure: The core rule is printed with a `says` and an `author_guide` that the structure profile does not hold
#[test]
fn each_core_rule_is_printed_with_texts_of_the_core() {
    let guide = desk_guide("");
    for (id, says, author_guide) in CORE_TEXTS {
        let block = guide.rule_block(id, &[]);
        assert!(block.contains(says), "{id} lacks its says {says:?}:\n{}", guide.text);
        assert!(block.contains(author_guide), "{id} lacks its author_guide {author_guide:?}:\n{}", guide.text);
    }
}

// behavior-alpha-14-structure: The core rule that a file holds no code together with tests stands in the group of the role test
// behavior-alpha-14-structure: That rule also stands in the group of the role apparatus
// behavior-alpha-14-structure: That rule also stands in the group of each code role
#[test]
fn the_rule_on_separate_files_stands_with_every_role_it_judges() {
    let guide = desk_guide("");
    let roles: Vec<String> = CODE_ROLES.iter().chain(&["test", "apparatus"]).map(|role| format!("role {role}")).collect();
    let groups: Vec<&str> = roles.iter().map(String::as_str).collect();
    guide.expect_groups(SEPARATE_FILES_RULE, &groups);
}

// behavior-alpha-14-structure: The core rule that a kind claims every file in a managed folder stands in the group of the whole area
#[test]
fn the_rule_on_unclaimed_files_stands_with_the_whole_area() {
    let guide = desk_guide("");
    guide.expect_groups(EVERY_FILE_RULE, &[WHOLE_AREA]);
}

// behavior-alpha-14-structure: The core rule on unreached code stands in the group of the role operation
// behavior-alpha-14-structure: The core rule on unreached code stands in the group of the role private
// behavior-alpha-14-structure: The core rule on unreached code stands in the group of the role shared
#[test]
fn the_rule_on_unreached_code_stands_with_the_roles_it_judges() {
    let guide = desk_guide("");
    guide.expect_groups(REACHED_CODE_RULE, &["role operation", "role private", "role shared"]);
}

// behavior-alpha-14-structure: The core rule on unreached apparatus stands in the group of the role apparatus
#[test]
fn the_rule_on_unreached_apparatus_stands_with_the_apparatus() {
    let guide = desk_guide("");
    guide.expect_groups(REACHED_APPARATUS_RULE, &["role apparatus"]);
}

// behavior-alpha-14-structure: The core rule that a marked test stands in a unit of the role test stands in the group of the role test
#[test]
fn the_rule_on_marked_tests_stands_with_the_tests() {
    let guide = desk_guide("");
    guide.expect_groups(MARKED_TEST_RULE, &["role test"]);
}

// The rules about library areas

/// The sample whose area `all` has a structure profile and no component.
fn library_guide() -> Guide {
    let repo = desk_with_files(&desk_profile(""), &[]);
    repo.replace(PROJECT_FILE, COMPONENT, "");
    repo.commit_all("the desk as a library area");
    guide(&repo, &["all"])
}

// behavior-library-areas: `azimuth structure guide` of a library area prints the rule on offers in the group of the whole area
#[test]
fn a_library_area_is_guided_on_offers() {
    library_guide().expect_groups(OFFERS_RULE, &[WHOLE_AREA]);
}

// behavior-library-areas: `azimuth structure guide` of an area of a component does not print the rule on offers
#[test]
fn an_area_of_a_component_is_not_guided_on_offers() {
    let guide = desk_guide("");
    guide.expect(REFERENCES_RULE);
    guide.expect_none(OFFERS_RULE);
}

// behavior-library-areas: `azimuth structure guide` of an area of a component and of a library area prints the rule on references in the groups of the roles operation, shared, private, global and setup
#[test]
fn every_area_is_guided_on_references_in_the_groups_of_the_code_roles() {
    let roles: Vec<String> = CODE_ROLES
        .iter()
        .map(|role| format!("role {role}"))
        .collect();
    let groups: Vec<&str> = roles.iter().map(String::as_str).collect();
    for guide in [desk_guide(""), library_guide()] {
        guide.expect_groups(REFERENCES_RULE, &groups);
    }
}

// behavior-library-areas: The rule on offers is printed with its `says` and the `author_guide` that the core holds
#[test]
fn the_rule_on_offers_is_printed_with_texts_of_the_core() {
    let guide = library_guide();
    let block = guide.rule_block(OFFERS_RULE, &[]);
    for text in [
        "An area of no component offers nothing.",
        "Map a route and write its handler in an area of the component that serves the route.",
    ] {
        assert!(
            block.contains(text),
            "{OFFERS_RULE} lacks {text:?}:\n{}",
            guide.text
        );
    }
}

// behavior-library-areas: The rule on references is printed with its `says` and the `author_guide` that the core holds
#[test]
fn the_rule_on_references_is_printed_with_texts_of_the_core() {
    let guide = desk_guide("");
    let (_, says, author_guide) = CORE_TEXTS[6];
    let block = guide.rule_block(REFERENCES_RULE, &[]);
    for text in [says, author_guide] {
        assert!(
            block.contains(text),
            "{REFERENCES_RULE} lacks {text:?}:\n{}",
            guide.text
        );
    }
}

// Wrong arguments and areas with no structure profile

// behavior-alpha-14-structure: An area that the project file does not declare is a wrong argument of `azimuth structure guide`, with status 2
#[test]
fn an_area_that_is_not_declared_is_a_wrong_argument() {
    let repo = desk_with_files(&desk_profile(""), &[]);
    guide(&repo, &["all"]);
    for areas in [&["basement"][..], &["all", "basement"][..]] {
        let mut args = vec!["structure", "guide"];
        args.extend_from_slice(areas);
        let output = repo.azimuth(&args);
        output.expect_status(2);
        assert!(output.text().contains("basement"), "the area is not named:\n{}", output.text());
    }
}

// behavior-alpha-14-structure: `azimuth structure guide` with no area is a wrong argument, with status 2
#[test]
fn the_guide_of_no_area_is_a_wrong_argument() {
    let repo = desk_with_files(&desk_profile(""), &[]);
    guide(&repo, &["all"]);
    let output = repo.azimuth(&["structure", "guide"]);
    output.expect_status(2);
    assert!(output.stderr.contains("area"), "the message does not ask for an area:\n{}", output.stderr);
    assert!(!output.stderr.contains("unknown command"), "{}", output.stderr);
}

// behavior-alpha-14-structure: For an area with no structure profile `azimuth structure guide` says that the area has none
// behavior-alpha-14-structure: For such an area the command ends with status 0
#[test]
fn an_area_with_no_structure_profile_is_said_to_have_none() {
    let repo = Repo::sample();
    let output = repo.azimuth(&["structure", "guide", "all"]);
    output.expect_status(0);
    assert!(
        output.stdout.contains("all") && output.stdout.contains("no structure profile"),
        "{}",
        output.stdout
    );
}
