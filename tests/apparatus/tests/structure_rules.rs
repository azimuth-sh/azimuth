//! The behaviors of step 13 of docs/increments/alpha-14-structure.md: the rules, the need finders,
//! the declared facts, the resource finders and the reads entries of a structure profile. The
//! example is the sample's library desk, and the payouts workspace where one repository needs two
//! structure profiles.
//!
//! A test of a reading error first reads the same repository without the fault, so that it cannot
//! pass because the profile is refused for another reason. No test here asks `azimuth lint` for a
//! clean result, because a rule without planted cases is a finding and no reading error.

use azimuth_tests::*;

const PROFILE: &str = "azimuth/structure/desk.toml";
const CONCERN: &str = "azimuth/structure/slices.toml";
const COMPONENT: &str = "\n[[component]]\nname = \"desk\"\nareas = [\"all\"]\n";
const MOUNTS: &str = "mounts = [\".\"]\n";

const KIND: &str = "[[kind]]\nname = \"desk\"\nrole = \"operation\"\nmatch = { path = \"desk/{Name}.txt\" }\nunit_name = \"{Name}\"\n";

const ID: &str = "id = \"desk-units-stand-alone\"\n";
const SAYS: &str = "says = \"A desk unit does not use another desk unit.\"\n";
const WARN: &str = "level = \"warn\"\n";
const REVIEW: &str = "level = \"review\"\n";
const FORBIDDEN: &str = "forbidden = { reference = { from = { role = \"operation\" }, to = { role = \"operation\" } } }\n";
const REQUIRED: &str = "required = { reference = { from = { kind = \"desk\" }, to = { role = \"shared\" } } }\n";
const ALLOWED: &str = "allowed = { reference = { from = { kind = \"desk\" }, to = [{ role = \"shared\" }, { role = \"private\" }] } }\n";
const AUTHOR_GUIDE: &str = "author_guide = \"Move what two desk units need into shared code.\"\n";
const REVIEWER_GUIDE: &str = "reviewer_guide = \"Does the unit do one operation?\"\n";

const NEED_NAME: &str = "name = \"tests-call-desk\"\n";
const RECEIVER: &str = "receiver = \"System.Net.Http.HttpClient\"\n";

const FACT_NAME: &str = "name = \"low_level_http\"\n";
const SELECT: &str = "select = [{ creation = { type = [\"System.Net.Sockets.Socket\"] } }]\n";
const COLUMNS: &str = "columns = { api = \"callee\" }\n";

const RESOURCE_KIND: &str = "kind = \"setting\"\n";
const EDGE: &str = "edge = \"uses\"\n";
const RESOURCE_SELECT: &str = "select = [{ call = { method = [\"GetValue\"] } }]\n";
const RESOURCE_NAME: &str = "name = \"argument_text:0\"\n";
const RESOURCE_FILES: &str = "files = \"desk/**/appsettings*.json\"\n";
const KEYS: &str = "keys = \"json\"\n";

const READS_FILES: &str = "files = \"desk/templates/**\"\n";
const READS_BY: &str = "by = \"Desk.Templates.Reader\"\n";

/// The kind of the desk followed by one entry of a table, built from its lines.
fn entry(table: &str, lines: &[&str]) -> String {
    format!("{KIND}\n[[{table}]]\n{}", lines.concat())
}

fn entries(table: &str, all: &[&[&str]]) -> String {
    let entries: String = all.iter().map(|lines| format!("\n[[{table}]]\n{}", lines.concat())).collect();
    format!("{KIND}{entries}")
}

fn rule(lines: &[&str]) -> String {
    entry("rule", lines)
}

fn warn_rule() -> String {
    rule(&[ID, SAYS, WARN, FORBIDDEN])
}

fn review_rule() -> String {
    rule(&[ID, SAYS, REVIEW, AUTHOR_GUIDE, REVIEWER_GUIDE])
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

fn read_clean(repo: &Repo) {
    repo.azimuth(&["status", "--json"]).expect_status(0);
}

fn clean_desk(profile: &str) -> Repo {
    let repo = desk_with_files(profile, &[]);
    read_clean(&repo);
    repo
}

/// The sound profile is read, and the faulty one is a reading error in the profile.
fn expect_fault(sound: &str, faulty: &str, words: &[&str]) {
    assert_ne!(sound, faulty);
    let repo = clean_desk(sound);
    repo.write(PROFILE, faulty);
    repo.expect_reading_error_naming(PROFILE, words);
}

/// The model repository of the payouts workspace with the areas `api` and `worker`, each with a
/// component and the structure profile `azimuth/structure/<area>.toml`.
fn two_profiles(api: &str, worker: &str, files: &[(&str, &str)]) -> Workspace {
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
    for (path, text) in files {
        model.write(path, text);
    }
    model.commit_all("the structure profiles of api and worker");
    workspace
}

fn warn_table(id: &str) -> String {
    format!("\n[[rule]]\nid = \"{id}\"\n{SAYS}{WARN}{FORBIDDEN}")
}

fn expect_error_in_one_of(repo: &Repo, files: [&str; 2], word: &str) {
    let errors = repo.reading_errors();
    assert!(
        errors.iter().any(|error| {
            files.iter().any(|file| error["file"] == *file) && error["message"].as_str().is_some_and(|message| message.contains(word))
        }),
        "no error of {files:?} holds {word}: {errors:#?}"
    );
}

// Rules and their verdicts

// behavior-alpha-14-structure: A `[[rule]]` with `id`, `says` and one of `forbidden`, `required` and `allowed` is read with no reading error
#[test]
fn a_rule_with_one_verdict_is_read() {
    for verdict in [FORBIDDEN, REQUIRED, ALLOWED] {
        clean_desk(&rule(&[ID, SAYS, verdict]));
    }
    let over_facts = [
        "forbidden = { fact = \"low_level_http\", in_roles = [\"test\", \"apparatus\"] }\n",
        "forbidden = { fact = \"file_units\", where = [{ file = \"**/*.cs\", units = { above = 1 } }] }\n",
        "forbidden = { fact = \"file_units\", where = [{ file = { glob = \"**/*.cs\" }, units = { below = 3 } }] }\n",
        "required = { fact = \"low_level_http\", where = [{ api = [\"Send\", \"Connect\"] }, { api = { in = [\"Send\"] } }] }\n",
        "forbidden = { fact = \"low_level_http\", where = [{ api = { not_in = [\"Send\"] } }, { api = { not_in = \"extension_points\" } }] }\n",
        "forbidden = { fact = \"low_level_http\", where = [{ api = { outside_folder_of_file = true } }] }\n",
        "allowed = { fact = \"package\", column = \"package\", values = [\"MediatR\"], where = [{ project = \"Desk.Tests\" }] }\n",
    ];
    for verdict in over_facts {
        let profile = format!(
            "extension_points = [\"Desk.ISeeder\"]\n{}\n[[fact]]\n{FACT_NAME}{SELECT}{COLUMNS}",
            rule(&[ID, SAYS, verdict])
        );
        clean_desk(&profile);
    }
}

// behavior-alpha-14-structure: A rule with two of `forbidden`, `required` and `allowed` is a reading error
#[test]
fn a_rule_with_two_verdicts_is_a_reading_error() {
    for (first, second, words) in [
        (FORBIDDEN, REQUIRED, ["forbidden", "required"]),
        (FORBIDDEN, ALLOWED, ["forbidden", "allowed"]),
        (REQUIRED, ALLOWED, ["required", "allowed"]),
    ] {
        expect_fault(&rule(&[ID, SAYS, first]), &rule(&[ID, SAYS, first, second]), &words);
    }
}

// behavior-alpha-14-structure: A rule with no `level = "review"` and none of the three is a reading error
#[test]
fn a_rule_with_no_verdict_is_a_reading_error() {
    expect_fault(&warn_rule(), &rule(&[ID, SAYS, WARN]), &["forbidden"]);
    expect_fault(&rule(&[ID, SAYS, FORBIDDEN]), &rule(&[ID, SAYS]), &["forbidden"]);
    expect_fault(&review_rule(), &rule(&[ID, SAYS, AUTHOR_GUIDE, REVIEWER_GUIDE]), &["forbidden"]);
}

// Rules that a reviewer judges

// behavior-alpha-14-structure: A rule with `level = "review"`, `says`, `author_guide` and `reviewer_guide` and no verdict is read with no reading error
#[test]
fn a_review_rule_with_its_guides_is_read() {
    clean_desk(&review_rule());
}

// behavior-alpha-14-structure: A rule with `level = "review"` and a verdict is a reading error
#[test]
fn a_review_rule_with_a_verdict_is_a_reading_error() {
    for (verdict, word) in [(FORBIDDEN, "forbidden"), (REQUIRED, "required"), (ALLOWED, "allowed")] {
        expect_fault(&review_rule(), &rule(&[ID, SAYS, REVIEW, AUTHOR_GUIDE, REVIEWER_GUIDE, verdict]), &[word]);
    }
}

// behavior-alpha-14-structure: A rule with `level = "review"` and `planted` is a reading error
#[test]
fn a_review_rule_with_planted_cases_is_a_reading_error() {
    let planted = "planted = \"azimuth/structure/planted/one-operation\"\n";
    expect_fault(&review_rule(), &rule(&[ID, SAYS, REVIEW, AUTHOR_GUIDE, REVIEWER_GUIDE, planted]), &["planted"]);
}

// behavior-alpha-14-structure: A rule with `level = "review"` and no `author_guide` is a reading error
#[test]
fn a_review_rule_with_no_author_guide_is_a_reading_error() {
    expect_fault(&review_rule(), &rule(&[ID, SAYS, REVIEW, REVIEWER_GUIDE]), &["author_guide"]);
}

// behavior-alpha-14-structure: A rule with `level = "review"` and no `reviewer_guide` is a reading error
#[test]
fn a_review_rule_with_no_reviewer_guide_is_a_reading_error() {
    expect_fault(&review_rule(), &rule(&[ID, SAYS, REVIEW, AUTHOR_GUIDE]), &["reviewer_guide"]);
}

// The keys of a rule

// behavior-alpha-14-structure: A `[[rule]]` with no `id` or no `says` is a reading error
#[test]
fn a_rule_with_no_id_or_no_says_is_a_reading_error() {
    expect_fault(&warn_rule(), &rule(&[SAYS, WARN, FORBIDDEN]), &["`id`"]);
    expect_fault(&warn_rule(), &rule(&[ID, WARN, FORBIDDEN]), &["`says`"]);
}

// behavior-alpha-14-structure: A `level` other than `warn` or `review` is a reading error
#[test]
fn a_level_other_than_warn_or_review_is_a_reading_error() {
    for level in ["level = \"error\"\n", "level = \"off\"\n"] {
        expect_fault(&warn_rule(), &rule(&[ID, SAYS, level, FORBIDDEN]), &["level"]);
    }
}

// behavior-alpha-14-structure: Two rules with one id in one structure profile are a reading error
#[test]
fn a_rule_id_twice_in_one_file_is_a_reading_error() {
    let once: &[&str] = &[ID, SAYS, WARN, FORBIDDEN];
    expect_fault(&warn_rule(), &entries("rule", &[once, once]), &["desk-units-stand-alone"]);

    let own = format!("include = [\"{CONCERN}\"]\n{KIND}");
    let one = warn_table("slices-stand-alone");
    let repo = desk_with_files(&own, &[(CONCERN, one.as_str())]);
    read_clean(&repo);
    repo.write(CONCERN, &format!("{one}{one}"));
    repo.expect_reading_error_naming(CONCERN, &["slices-stand-alone"]);
}

// behavior-alpha-14-structure: A rule with `applies_to` that names a kind, a role or a folder is read with no reading error
#[test]
fn a_rule_that_says_where_it_applies_is_read() {
    for applies_to in ["applies_to = { kind = \"desk\" }\n", "applies_to = { role = \"test\" }\n", "applies_to = { folder = \"desk\" }\n"] {
        clean_desk(&format!("managed = [\"desk\"]\n\n{}", rule(&[ID, SAYS, WARN, FORBIDDEN, applies_to])));
        clean_desk(&format!("managed = [\"desk\"]\n\n{}", rule(&[ID, SAYS, REVIEW, AUTHOR_GUIDE, REVIEWER_GUIDE, applies_to])));
    }
}

// behavior-alpha-14-structure: A rule with the key `guide` is a reading error
#[test]
fn a_rule_with_the_key_guide_is_a_reading_error() {
    expect_fault(&warn_rule(), &rule(&[ID, SAYS, WARN, FORBIDDEN, "guide = \"Move it.\"\n"]), &["`guide`"]);
}

// behavior-alpha-14-structure: A rule with the key `leaves` is a reading error
#[test]
fn a_rule_with_the_key_leaves_is_a_reading_error() {
    expect_fault(&warn_rule(), &rule(&[ID, SAYS, WARN, FORBIDDEN, "leaves = [\"desk\"]\n"]), &["`leaves`"]);
}

// behavior-alpha-14-structure: A rule with the key `fix` is a reading error
#[test]
fn a_rule_with_the_key_fix_is_a_reading_error() {
    expect_fault(&warn_rule(), &rule(&[ID, SAYS, WARN, FORBIDDEN, "fix = \"Move it.\"\n"]), &["`fix`"]);
}

// Rule ids across the files of a repository

// behavior-alpha-14-structure: The same rule id in two files of one repository is a reading error
#[test]
fn a_rule_id_in_the_profiles_of_two_areas_is_a_reading_error() {
    let api = format!("{KIND}{}", warn_table("api-slices-stand-alone"));
    let worker = format!("{KIND}{}", warn_table("worker-slices-stand-alone"));
    let workspace = two_profiles(&api, &worker, &[]);
    read_clean(&workspace.model);
    workspace.model.write("azimuth/structure/worker.toml", &api);
    expect_error_in_one_of(
        &workspace.model,
        ["azimuth/structure/api.toml", "azimuth/structure/worker.toml"],
        "api-slices-stand-alone",
    );
}

// behavior-alpha-14-structure: The same rule id in two files of one repository is a reading error
#[test]
fn a_rule_id_in_the_concern_files_of_two_areas_is_a_reading_error() {
    let api_concern = "azimuth/structure/api-rules.toml";
    let worker_concern = "azimuth/structure/worker-rules.toml";
    let api = format!("include = [\"{api_concern}\"]\n{KIND}");
    let worker = format!("include = [\"{worker_concern}\"]\n{KIND}");
    let api_rules = warn_table("api-slices-stand-alone");
    let worker_rules = warn_table("worker-slices-stand-alone");
    let workspace = two_profiles(&api, &worker, &[(api_concern, api_rules.as_str()), (worker_concern, worker_rules.as_str())]);
    read_clean(&workspace.model);
    workspace.model.write(worker_concern, &api_rules);
    expect_error_in_one_of(&workspace.model, [api_concern, worker_concern], "api-slices-stand-alone");
}

// behavior-alpha-14-structure: A concern file that several structure profiles include gives no reading error for its rule ids
#[test]
fn a_concern_file_of_two_profiles_counts_once() {
    let concern = "azimuth/structure/validation.toml";
    let profile = format!("include = [\"{concern}\"]\n{KIND}");
    let rules = warn_table("requests-are-validated");
    let workspace = two_profiles(&profile, &profile, &[(concern, rules.as_str())]);
    read_clean(&workspace.model);
}

// The forms of a verdict

// behavior-alpha-14-structure: A verdict with the form `reference`, with `from` and `to`, is read with no reading error
#[test]
fn a_reference_verdict_is_read() {
    for verdict in [
        "forbidden = { reference = { from = { kind = \"desk\" }, to = { kind = \"desk\" } } }\n",
        "forbidden = { reference = { from = { role = \"operation\" }, to = [{ role = \"apparatus\" }, { kind = \"desk\" }] } }\n",
        "required = { reference = { from = { path = \"desk/**\" }, to = { path = \"shared/**\" } } }\n",
        "allowed = { reference = { from = { kind = \"desk\" }, to = [{ role = \"shared\" }, { path = \"shared/**\" }] } }\n",
    ] {
        clean_desk(&rule(&[ID, SAYS, WARN, verdict]));
    }
}

// behavior-alpha-14-structure: A verdict with a form other than `reference` and `fact` is a reading error
#[test]
fn a_verdict_of_another_form_is_a_reading_error() {
    for key in ["forbidden", "required", "allowed"] {
        let faulty = format!("{key} = {{ naming = {{ kind = \"desk\" }} }}\n");
        expect_fault(&warn_rule(), &rule(&[ID, SAYS, WARN, &faulty]), &["naming"]);
    }
}

// behavior-alpha-14-structure: A rule of one file that names a kind of another file of the structure profile is read with no reading error
#[test]
fn a_rule_that_names_a_kind_of_another_file_is_read() {
    let own = format!(
        "include = [\"{CONCERN}\"]\n{}",
        rule(&[ID, SAYS, WARN, "forbidden = { reference = { from = { kind = \"desk\" }, to = { kind = \"harness\" } } }\n"])
    );
    let concern = "[[kind]]\nname = \"harness\"\nrole = \"apparatus\"\nmatch = { path = \"harness/{Name}.cs\" }\nunit_name = \"{Name}\"\n\n[[rule]]\nid = \"harnesses-use-no-desk-unit\"\nsays = \"A harness does not use a desk unit.\"\nlevel = \"warn\"\nforbidden = { reference = { from = { kind = \"harness\" }, to = { kind = \"desk\" } } }\n";
    let repo = desk_with_files(&own, &[(CONCERN, concern)]);
    read_clean(&repo);
}

// Need finders

// behavior-alpha-14-structure: A `[[need]]` entry with `name`, one of `receiver`, `function`, `client`, `base` and `host`, and `guarded_by` is read with no reading error
#[test]
fn a_need_finder_with_each_way_to_pick_calls_is_read() {
    let guard = "guarded_by = [\"desk-units-stand-alone\"]\n";
    for way in [
        RECEIVER,
        "function = \"fetch\"\n",
        "client = \"bank\"\n",
        "base = \"WebsiteUrl\"\n",
        "host = \"bank.example\"\n",
    ] {
        let profile = format!("{}\n[[need]]\n{NEED_NAME}{way}{guard}", warn_rule());
        clean_desk(&profile);
    }
    let every_key = "kind = \"grpc\"\nmethods = [\"GotoAsync\"]\nfrom_side = \"browser\"\ncomponent = \"desk\"\nverb = \"GET\"\naddress = \"glob\"\nroute_argument = 1\noptions_argument = 2\nspread_has_no_method = true\n";
    let profile = format!("link_kinds = [\"grpc\"]\n{}\n[[need]]\n{NEED_NAME}{RECEIVER}{every_key}{guard}", warn_rule());
    clean_desk(&profile);
}

// behavior-alpha-14-structure: A `[[need]]` entry with `verb_argument` is read with no reading error
#[test]
fn a_need_finder_with_a_verb_argument_is_read() {
    clean_desk(&entry("need", &[NEED_NAME, RECEIVER, "route_argument = 1\nverb_argument = 0\n"]));
}

// behavior-alpha-14-structure: A `[[need]]` entry with `verb_call` is read with no reading error
#[test]
fn a_need_finder_with_a_verb_call_is_read() {
    clean_desk(&entry("need", &[NEED_NAME, "function = \"Request::builder\"\n", "verb_call = \"method\"\n"]));
}

// behavior-alpha-14-structure: A `[[need]]` entry with no `name` is a reading error
#[test]
fn a_need_finder_with_no_name_is_a_reading_error() {
    expect_fault(&entry("need", &[NEED_NAME, RECEIVER]), &entry("need", &[RECEIVER]), &["`name`"]);
}

// behavior-alpha-14-structure: A `[[need]]` entry with none of `receiver`, `function`, `client`, `base` and `host` is a reading error
#[test]
fn a_need_finder_that_picks_out_no_call_is_a_reading_error() {
    let component = "component = \"desk\"\n";
    expect_fault(&entry("need", &[NEED_NAME, RECEIVER, component]), &entry("need", &[NEED_NAME, component]), &["receiver"]);
}

// Declared facts

// behavior-alpha-14-structure: A `[[fact]]` with `name`, `select` and `columns` is read with no reading error
#[test]
fn a_fact_with_every_selection_and_value_form_is_read() {
    clean_desk(&entry("fact", &[FACT_NAME, SELECT, COLUMNS]));
    let select = concat!(
        "select = [\n",
        "  { call = { receiver = [\"System.Net.Sockets.Socket\"], receiver_not = [\"Desk.Client\"], method = [\"Connect\"] } },\n",
        "  { call = {} },\n",
        "  { creation = { type = [\"System.Net.Sockets.Socket\"] } },\n",
        "  { declaration = { implements = [\"Desk.IEndpoint\"] } },\n",
        "  { argument = { type = [\"System.Type\"], callee_outside_repository = true } },\n",
        "  { statements = { in_method = \"Register\", in_role = \"setup\" } },\n",
        "  { members = { of_type_named = \"Request\", nested_in_kind = \"desk\" } },\n",
        "]\n",
    );
    let columns = concat!(
        "[fact.columns]\n",
        "method = \"callee_name\"\n",
        "api = \"callee\"\n",
        "form = \"argument_form:0\"\n",
        "route = \"argument_text:0\"\n",
        "service = \"type_argument:0\"\n",
        "head = \"type_argument:first\"\n",
        "tail = \"type_argument:last\"\n",
        "only = \"only_argument_type\"\n",
        "member = \"member_name\"\n",
        "member_of = \"member_type\"\n",
        "declared = \"type_name\"\n",
        "nested = \"container_kind\"\n",
        "static = \"container_static\"\n",
        "first = { first_of = [\"argument_text:0\", \"callee_name\"] }\n",
        "registered = { call_on = \"Desk.IServices\", reads = [\"service\"] }\n",
        "called = { call_on = \"Desk.IServices\" }\n",
        "file_of = { declared_at = \"service\" }\n",
    );
    clean_desk(&entry("fact", &[FACT_NAME, select, columns]));
}

// behavior-alpha-14-structure: A selection of a `[[fact]]` in a form that the design does not list is a reading error
#[test]
fn a_selection_of_another_form_is_a_reading_error() {
    let sound = entry("fact", &[FACT_NAME, SELECT, COLUMNS]);
    for select in [
        "select = [{ macro = { name = [\"format\"] } }]\n",
        "select = [{ creation = { type = [\"Desk.Socket\"] } }, { macro = { name = [\"format\"] } }]\n",
    ] {
        expect_fault(&sound, &entry("fact", &[FACT_NAME, select, COLUMNS]), &["macro"]);
    }
}

// behavior-alpha-14-structure: A column of a `[[fact]]` with a value form that the design does not list is a reading error
#[test]
fn a_column_of_another_value_form_is_a_reading_error() {
    let sound = entry("fact", &[FACT_NAME, SELECT, COLUMNS]);
    for (value, word) in [
        ("\"callee_colour\"", "callee_colour"),
        ("{ last_of = [\"callee\"] }", "last_of"),
        ("{ first_of = [\"callee\", \"callee_colour\"] }", "callee_colour"),
    ] {
        let columns = format!("columns = {{ api = {value} }}\n");
        expect_fault(&sound, &entry("fact", &[FACT_NAME, SELECT, &columns]), &[word]);
    }
}

// behavior-alpha-14-structure: A `[[fact]]` with no `name`, `select` or `columns` is a reading error
#[test]
fn a_fact_with_a_required_key_missing_is_a_reading_error() {
    let sound = entry("fact", &[FACT_NAME, SELECT, COLUMNS]);
    expect_fault(&sound, &entry("fact", &[SELECT, COLUMNS]), &["`name`"]);
    expect_fault(&sound, &entry("fact", &[FACT_NAME, COLUMNS]), &["`select`"]);
    expect_fault(&sound, &entry("fact", &[FACT_NAME, SELECT]), &["`columns`"]);
}

/// A fact of the desk that takes this name is a reading error.
fn expect_reserved_fact_name(reserved: &str) {
    let name = format!("name = \"{reserved}\"\n");
    expect_fault(
        &entry("fact", &[FACT_NAME, SELECT, COLUMNS]),
        &entry("fact", &[&name, SELECT, COLUMNS]),
        &[&format!("`{reserved}`")],
    );
}

// behavior-alpha-14-structure: A `[[fact]]` named `file_units` or `package` is a reading error
#[test]
fn a_fact_named_file_units_or_package_is_a_reading_error() {
    expect_reserved_fact_name("file_units");
    expect_reserved_fact_name("package");
}

// behavior-alpha-14-structure: A `[[fact]]` named `link` or `resource` is a reading error
#[test]
fn a_fact_named_link_or_resource_is_a_reading_error() {
    expect_reserved_fact_name("link");
    expect_reserved_fact_name("resource");
}

// Resource finders

// behavior-alpha-14-structure: A `[[resource]]` entry with `kind`, `edge`, `select` and `name` is read with no reading error
#[test]
fn a_resource_finder_over_code_is_read() {
    clean_desk(&entry("resource", &[RESOURCE_KIND, EDGE, RESOURCE_SELECT, RESOURCE_NAME]));
    clean_desk(&entry(
        "resource",
        &["kind = \"table\"\n", "edge = \"defines\"\n", RESOURCE_SELECT, RESOURCE_NAME, "separators = [\":\", \"__\"]\n"],
    ));
}

// behavior-alpha-14-structure: A `[[resource]]` entry with `kind`, `edge`, `files` and `keys` is read with no reading error
#[test]
fn a_resource_finder_over_files_is_read() {
    clean_desk(&entry("resource", &[RESOURCE_KIND, "edge = \"defines\"\n", RESOURCE_FILES, KEYS]));
    clean_desk(&entry("resource", &[RESOURCE_KIND, EDGE, RESOURCE_FILES, KEYS, "separators = [\":\"]\n"]));
}

// behavior-alpha-14-structure: A `[[resource]]` entry with no `kind` or no `edge` is a reading error
#[test]
fn a_resource_finder_with_no_kind_or_no_edge_is_a_reading_error() {
    let sound = entry("resource", &[RESOURCE_KIND, EDGE, RESOURCE_FILES, KEYS]);
    expect_fault(&sound, &entry("resource", &[EDGE, RESOURCE_FILES, KEYS]), &["`kind`"]);
    expect_fault(&sound, &entry("resource", &[RESOURCE_KIND, RESOURCE_FILES, KEYS]), &["`edge`"]);
}

// behavior-alpha-14-structure: A `[[resource]]` entry with `select` and no `name`, or with `files` and no `keys`, is a reading error
#[test]
fn a_resource_finder_that_reads_no_name_is_a_reading_error() {
    expect_fault(
        &entry("resource", &[RESOURCE_KIND, EDGE, RESOURCE_SELECT, RESOURCE_NAME]),
        &entry("resource", &[RESOURCE_KIND, EDGE, RESOURCE_SELECT]),
        &["`name`"],
    );
    expect_fault(
        &entry("resource", &[RESOURCE_KIND, EDGE, RESOURCE_FILES, KEYS]),
        &entry("resource", &[RESOURCE_KIND, EDGE, RESOURCE_FILES]),
        &["`keys`"],
    );
}

// Files that code reads by path

// behavior-alpha-14-structure: A `[[reads]]` entry with `files` and `by` is read with no reading error
#[test]
fn a_reads_entry_is_read() {
    clean_desk(&entry("reads", &[READS_FILES, READS_BY]));
}

// behavior-alpha-14-structure: A `[[reads]]` entry with no `files` or no `by` is a reading error
#[test]
fn a_reads_entry_with_no_files_or_no_by_is_a_reading_error() {
    let sound = entry("reads", &[READS_FILES, READS_BY]);
    expect_fault(&sound, &entry("reads", &[READS_BY]), &["`files`"]);
    expect_fault(&sound, &entry("reads", &[READS_FILES]), &["`by`"]);
}

// Paths that leave the repository

// behavior-alpha-14-structure: A `planted` folder that leaves the repository is a reading error
#[test]
fn a_planted_folder_outside_the_repository_is_a_reading_error() {
    let sound = rule(&[ID, SAYS, FORBIDDEN, "planted = \"azimuth/structure/planted/stand-alone\"\n"]);
    for folder in ["../outside", "desk/../../outside", "/outside/cases"] {
        let planted = format!("planted = \"{folder}\"\n");
        expect_fault(&sound, &rule(&[ID, SAYS, FORBIDDEN, &planted]), &["outside"]);
    }
}

// behavior-alpha-14-structure: A `reads` pattern that leaves the repository is a reading error
#[test]
fn a_reads_pattern_outside_the_repository_is_a_reading_error() {
    let sound = entry("reads", &[READS_FILES, READS_BY]);
    for pattern in ["../outside/**", "desk/../../outside/*.txt", "/outside/*.txt"] {
        let files = format!("files = \"{pattern}\"\n");
        expect_fault(&sound, &entry("reads", &[&files, READS_BY]), &["outside"]);
    }
}

// Cases that differ from a sound profile in one place

/// The sound profile is read once, and each faulty one in its place is a reading error in the
/// profile.
fn expect_faults(sound: &str, faults: &[(String, Vec<&str>)]) {
    let repo = clean_desk(sound);
    for (faulty, words) in faults {
        assert_ne!(sound, faulty);
        // Shown only when the case fails.
        eprintln!("the faulty profile:\n{faulty}\nwords: {words:?}");
        repo.write(PROFILE, faulty);
        repo.expect_reading_error_naming(PROFILE, words);
    }
}

/// The profile with the one place that reads `from` changed to `to`.
fn swapped(sound: &str, from: &str, to: &str) -> String {
    assert_eq!(sound.matches(from).count(), 1, "{from}");
    sound.replace(from, to)
}

/// A rule that is enforced, with this verdict.
fn verdict_rule(verdict: &str) -> String {
    rule(&[ID, SAYS, verdict, "\n"])
}

fn selecting(select: &str) -> String {
    entry("fact", &[FACT_NAME, &format!("select = [{select}]\n"), COLUMNS])
}

const SHELF_MARK: &str = "shelf_mark = \"north\"\n";

const EVERY_SELECTION_KEY: &str = concat!(
    "select = [\n",
    "  { call = { receiver = [\"System.Net.Sockets.Socket\"], receiver_not = [\"Desk.Client\"], method = [\"Connect\"] } },\n",
    "  { creation = { type = [\"System.Net.Sockets.Socket\"] } },\n",
    "  { declaration = { implements = [\"Desk.IEndpoint\"] } },\n",
    "  { argument = { type = [\"System.Type\"], callee_outside_repository = true } },\n",
    "  { statements = { in_method = \"Register\", in_role = \"setup\" } },\n",
    "  { members = { of_type_named = \"Request\", nested_in_kind = \"desk\" } },\n",
    "]\n",
);

// Unknown keys

// behavior-alpha-14-structure: An unknown key in a `[[need]]` entry is a reading error
#[test]
fn an_unknown_key_on_a_need_finder_is_a_reading_error() {
    let sound = entry("need", &[NEED_NAME, RECEIVER]);
    expect_faults(
        &sound,
        &[
            (entry("need", &[NEED_NAME, RECEIVER, SHELF_MARK]), vec!["shelf_mark"]),
            (entry("need", &[NEED_NAME, RECEIVER, "guardedby = [\"desk-units-stand-alone\"]\n"]), vec!["guardedby"]),
        ],
    );
}

// behavior-alpha-14-structure: An unknown key in a `[[fact]]` entry is a reading error
#[test]
fn an_unknown_key_on_a_fact_is_a_reading_error() {
    let sound = entry("fact", &[FACT_NAME, SELECT, COLUMNS]);
    expect_faults(
        &sound,
        &[
            (entry("fact", &[FACT_NAME, SELECT, COLUMNS, SHELF_MARK]), vec!["shelf_mark"]),
            (entry("fact", &[FACT_NAME, SELECT, COLUMNS, "colums = { api = \"callee\" }\n"]), vec!["colums"]),
        ],
    );
}

// behavior-alpha-14-structure: An unknown key in a `[[resource]]` entry is a reading error
#[test]
fn an_unknown_key_on_a_resource_finder_is_a_reading_error() {
    let over_code: &[&str] = &[RESOURCE_KIND, EDGE, RESOURCE_SELECT, RESOURCE_NAME];
    let sound = entry("resource", over_code);
    expect_faults(
        &sound,
        &[
            (format!("{sound}{SHELF_MARK}"), vec!["shelf_mark"]),
            (entry("resource", &[RESOURCE_KIND, EDGE, RESOURCE_FILES, KEYS, "seperators = [\":\"]\n"]), vec!["seperators"]),
        ],
    );
}

// behavior-alpha-14-structure: An unknown key in a `[[reads]]` entry is a reading error
#[test]
fn an_unknown_key_on_a_reads_entry_is_a_reading_error() {
    let sound = entry("reads", &[READS_FILES, READS_BY]);
    expect_faults(&sound, &[(format!("{sound}{SHELF_MARK}"), vec!["shelf_mark"])]);
}

// behavior-alpha-14-structure: An unknown key in a verdict table, such as in `reference`, `from` or `to`, is a reading error
#[test]
fn an_unknown_key_in_a_verdict_table_is_a_reading_error() {
    let sound = verdict_rule(FORBIDDEN);
    let mut faults = Vec::new();
    for verdict in [
        "forbidden = { reference = { from = { role = \"operation\" }, to = { role = \"operation\" } }, shelf_mark = 1 }\n",
        "forbidden = { reference = { from = { role = \"operation\" }, to = { role = \"operation\" }, shelf_mark = 1 } }\n",
        "forbidden = { reference = { from = { role = \"operation\", shelf_mark = 1 }, to = { role = \"operation\" } } }\n",
        "required = { reference = { from = { kind = \"desk\" }, to = { role = \"shared\", shelf_mark = 1 } } }\n",
        "allowed = { reference = { from = { kind = \"desk\" }, to = [{ role = \"shared\" }, { role = \"private\", shelf_mark = 1 }] } }\n",
        "forbidden = { fact = \"low_level_http\", shelf_mark = 1 }\n",
    ] {
        faults.push((verdict_rule(verdict), vec!["shelf_mark"]));
    }
    expect_faults(&sound, &faults);
}

// behavior-alpha-14-structure: An unknown key in `applies_to` is a reading error
#[test]
fn an_unknown_key_in_applies_to_is_a_reading_error() {
    let applies_to = "applies_to = { kind = \"desk\" }\n";
    let faulty = "applies_to = { kind = \"desk\", shelf_mark = 1 }\n";
    let alone = "applies_to = { shelf_mark = \"desk\" }\n";
    expect_faults(
        &rule(&[ID, SAYS, WARN, FORBIDDEN, applies_to]),
        &[
            (rule(&[ID, SAYS, WARN, FORBIDDEN, faulty]), vec!["shelf_mark"]),
            (rule(&[ID, SAYS, WARN, FORBIDDEN, alone]), vec!["shelf_mark"]),
        ],
    );
    expect_faults(
        &rule(&[ID, SAYS, REVIEW, AUTHOR_GUIDE, REVIEWER_GUIDE, applies_to]),
        &[(rule(&[ID, SAYS, REVIEW, AUTHOR_GUIDE, REVIEWER_GUIDE, faulty]), vec!["shelf_mark"])],
    );
}

// behavior-alpha-14-structure: An unknown key in the test of one column in `where` is a reading error
#[test]
fn an_unknown_key_in_a_column_test_is_a_reading_error() {
    let over = |conditions: &str| verdict_over_declared(&format!("forbidden = {{ fact = \"low_level_http\", where = [{conditions}] }}\n"));
    let sound = over("{ api = { in = [\"Send\"] } }");
    let mut faults = Vec::new();
    for conditions in [
        "{ api = { shelf_mark = \"Send\" } }",
        "{ api = { in = [\"Send\"], shelf_mark = 1 } }",
        "{ api = { not_in = [\"Send\"], shelf_mark = 1 } }",
        "{ file = { glob = \"**/*.cs\", shelf_mark = 1 } }",
        "{ units = { above = 1, shelf_mark = 1 } }",
        "{ api = \"Send\" }, { api = { shelf_mark = true } }",
    ] {
        faults.push((over(conditions), vec!["shelf_mark"]));
    }
    expect_faults(&sound, &faults);
}

// behavior-alpha-14-structure: An unknown key inside a selection form, such as in `call` or `creation`, is a reading error
#[test]
fn an_unknown_key_inside_a_selection_form_is_a_reading_error() {
    let sound = entry("fact", &[FACT_NAME, EVERY_SELECTION_KEY, COLUMNS]);
    let mut faults = Vec::new();
    for form in ["call", "creation", "declaration", "argument", "statements", "members"] {
        let opening = format!("{form} = {{ ");
        let with_mark = format!("{opening}shelf_mark = 1, ");
        faults.push((swapped(&sound, &opening, &with_mark), vec!["shelf_mark"]));
    }
    faults.push((selecting("{ call = { metod = [\"Connect\"] } }"), vec!["metod"]));
    faults.push((
        entry("resource", &[RESOURCE_KIND, EDGE, "select = [{ call = { metod = [\"GetValue\"] } }]\n", RESOURCE_NAME]),
        vec!["metod"],
    ));
    expect_faults(&sound, &faults);
}

// Values of the wrong TOML type

// behavior-alpha-14-structure: A key of a `[[rule]]` with a value of the wrong TOML type is a reading error
#[test]
fn a_rule_value_of_the_wrong_type_is_a_reading_error() {
    let applies_to = "applies_to = { kind = \"desk\", role = \"test\", folder = \"desk\" }\n";
    let planted = "planted = \"azimuth/structure/planted/stand-alone\"\n";
    let sound = format!("managed = [\"desk\"]\n\n{}", rule(&[ID, SAYS, WARN, FORBIDDEN, applies_to, AUTHOR_GUIDE, REVIEWER_GUIDE, planted]));
    let mut faults = Vec::new();
    for (line, faulty, key) in [
        (ID, "id = 3\n", "`id`"),
        (SAYS, "says = [\"A desk unit.\"]\n", "`says`"),
        (WARN, "level = 1\n", "`level`"),
        (FORBIDDEN, "forbidden = \"desk\"\n", "`forbidden`"),
        (FORBIDDEN, "required = 1\n", "`required`"),
        (FORBIDDEN, "allowed = [\"desk\"]\n", "`allowed`"),
        (applies_to, "applies_to = \"desk\"\n", "`applies_to`"),
        (applies_to, "applies_to = { kind = 1 }\n", "`kind`"),
        (applies_to, "applies_to = { role = true }\n", "`role`"),
        (applies_to, "applies_to = { folder = 1 }\n", "`folder`"),
        (AUTHOR_GUIDE, "author_guide = 1\n", "`author_guide`"),
        (REVIEWER_GUIDE, "reviewer_guide = [\"One operation?\"]\n", "`reviewer_guide`"),
        (planted, "planted = 1\n", "`planted`"),
    ] {
        faults.push((swapped(&sound, line, faulty), vec![key]));
    }
    expect_faults(&sound, &faults);

    let review = review_rule();
    expect_faults(
        &review,
        &[
            (swapped(&review, AUTHOR_GUIDE, "author_guide = 1\n"), vec!["`author_guide`"]),
            (swapped(&review, REVIEWER_GUIDE, "reviewer_guide = 1\n"), vec!["`reviewer_guide`"]),
        ],
    );
}

// behavior-alpha-14-structure: A key of a `[[rule]]` with a value of the wrong TOML type is a reading error
#[test]
fn a_verdict_value_of_the_wrong_type_is_a_reading_error() {
    let reference = "allowed = { reference = { from = { kind = \"desk\", role = \"operation\", path = \"desk/**\" }, to = [{ role = \"shared\" }] } }\n";
    let sound = verdict_rule(reference);
    let mut faults = Vec::new();
    for (from, to, key) in [
        ("kind = \"desk\"", "kind = 1", "`kind`"),
        ("role = \"operation\", path", "role = 1, path", "`role`"),
        ("path = \"desk/**\"", "path = true", "`path`"),
        ("to = [{ role = \"shared\" }]", "to = 3", "`to`"),
        ("to = [{ role = \"shared\" }]", "to = [3]", "`to`"),
        ("from = { kind = \"desk\", role = \"operation\", path = \"desk/**\" }", "from = \"desk\"", "`from`"),
    ] {
        faults.push((swapped(&sound, from, to), vec![key]));
    }
    faults.push((verdict_rule("forbidden = { reference = \"desk\" }\n"), vec!["`reference`"]));
    expect_faults(&sound, &faults);

    let over_facts = "allowed = { fact = \"package\", in_roles = [\"test\"], where = [{ project = \"Desk.Tests\" }], column = \"package\", values = [\"MediatR\"] }\n";
    let sound = verdict_rule(over_facts);
    let mut faults = Vec::new();
    for (from, to, key) in [
        ("fact = \"package\"", "fact = 1", "`fact`"),
        ("in_roles = [\"test\"]", "in_roles = 1", "`in_roles`"),
        ("in_roles = [\"test\"]", "in_roles = [1]", "`in_roles`"),
        ("where = [{ project = \"Desk.Tests\" }]", "where = \"Desk.Tests\"", "`where`"),
        ("where = [{ project = \"Desk.Tests\" }]", "where = [1]", "`where`"),
        ("column = \"package\"", "column = 1", "`column`"),
        ("values = [\"MediatR\"]", "values = 1", "`values`"),
        ("values = [\"MediatR\"]", "values = [1]", "`values`"),
        ("project = \"Desk.Tests\"", "project = { in = 1 }", "`in`"),
        ("project = \"Desk.Tests\"", "project = { not_in = 1 }", "`not_in`"),
        ("project = \"Desk.Tests\"", "project = { glob = 1 }", "`glob`"),
        ("project = \"Desk.Tests\"", "project = { above = \"1\" }", "`above`"),
        ("project = \"Desk.Tests\"", "project = { below = true }", "`below`"),
        ("project = \"Desk.Tests\"", "project = { outside_folder_of_file = \"yes\" }", "`outside_folder_of_file`"),
    ] {
        faults.push((swapped(&sound, from, to), vec![key]));
    }
    expect_faults(&sound, &faults);
}

// behavior-alpha-14-structure: A key of a `[[need]]` entry with a value of the wrong TOML type is a reading error
#[test]
fn a_need_value_of_the_wrong_type_is_a_reading_error() {
    let keys = [
        ("name", "\"tests-call-desk\"", "3"),
        ("kind", "\"grpc\"", "3"),
        ("guarded_by", "[\"desk-units-stand-alone\"]", "3"),
        ("receiver", "\"System.Net.Http.HttpClient\"", "3"),
        ("function", "\"fetch\"", "3"),
        ("client", "\"bank\"", "3"),
        ("base", "\"WebsiteUrl\"", "3"),
        ("host", "\"bank.example\"", "3"),
        ("methods", "[\"GotoAsync\"]", "3"),
        ("from_side", "\"browser\"", "1"),
        ("component", "\"desk\"", "1"),
        ("verb", "\"GET\"", "1"),
        ("address", "\"glob\"", "1"),
        ("route_argument", "1", "\"1\""),
        ("options_argument", "2", "\"2\""),
        ("verb_argument", "0", "\"0\""),
        ("verb_call", "\"method\"", "1"),
        ("spread_has_no_method", "true", "\"yes\""),
    ];
    let lines: String = keys.iter().map(|(key, value, _)| format!("{key} = {value}\n")).collect();
    let sound = format!("link_kinds = [\"grpc\"]\n{}\n[[need]]\n{lines}", warn_rule());
    let words: Vec<String> = keys.iter().map(|(key, _, _)| format!("`{key}`")).collect();
    let mut faults = Vec::new();
    for ((key, value, wrong), word) in keys.iter().zip(&words) {
        let faulty = swapped(&sound, &format!("\n{key} = {value}\n"), &format!("\n{key} = {wrong}\n"));
        faults.push((faulty, vec![word.as_str()]));
    }
    for (key, value) in [("guarded_by", "[\"desk-units-stand-alone\"]"), ("methods", "[\"GotoAsync\"]")] {
        let faulty = swapped(&sound, &format!("\n{key} = {value}\n"), &format!("\n{key} = [1]\n"));
        let word = words.iter().find(|word| **word == format!("`{key}`")).unwrap();
        faults.push((faulty, vec![word.as_str()]));
    }
    expect_faults(&sound, &faults);
}

// behavior-alpha-14-structure: A key of a `[[fact]]` entry with a value of the wrong TOML type is a reading error
#[test]
fn a_fact_value_of_the_wrong_type_is_a_reading_error() {
    let columns = "columns = { api = \"callee\", sent = { call_on = \"Desk.IServices\", reads = [\"api\"] }, at = { declared_at = \"api\" }, first = { first_of = [\"callee\"] } }\n";
    let sound = entry("fact", &[FACT_NAME, EVERY_SELECTION_KEY, columns]);
    let mut faults = vec![
        (entry("fact", &["name = 3\n", SELECT, COLUMNS]), vec!["`name`"]),
        (entry("fact", &[FACT_NAME, "select = \"call\"\n", COLUMNS]), vec!["`select`"]),
        (entry("fact", &[FACT_NAME, "select = [1]\n", COLUMNS]), vec!["`select`"]),
        (entry("fact", &[FACT_NAME, SELECT, "columns = \"callee\"\n"]), vec!["`columns`"]),
        (selecting("{ call = \"Connect\" }"), vec!["`call`"]),
    ];
    for (from, to, key) in [
        ("receiver = [\"System.Net.Sockets.Socket\"]", "receiver = 1", "`receiver`"),
        ("receiver_not = [\"Desk.Client\"]", "receiver_not = 1", "`receiver_not`"),
        ("method = [\"Connect\"]", "method = [1]", "`method`"),
        ("creation = { type = [\"System.Net.Sockets.Socket\"] }", "creation = { type = 1 }", "`type`"),
        ("implements = [\"Desk.IEndpoint\"]", "implements = 1", "`implements`"),
        ("argument = { type = [\"System.Type\"],", "argument = { type = true,", "`type`"),
        ("callee_outside_repository = true", "callee_outside_repository = \"yes\"", "`callee_outside_repository`"),
        ("in_method = \"Register\"", "in_method = 1", "`in_method`"),
        ("in_role = \"setup\"", "in_role = 1", "`in_role`"),
        ("of_type_named = \"Request\"", "of_type_named = 1", "`of_type_named`"),
        ("nested_in_kind = \"desk\"", "nested_in_kind = 1", "`nested_in_kind`"),
        ("api = \"callee\",", "api = 1,", "`api`"),
        ("call_on = \"Desk.IServices\"", "call_on = 1", "`call_on`"),
        ("reads = [\"api\"]", "reads = 1", "`reads`"),
        ("declared_at = \"api\"", "declared_at = 1", "`declared_at`"),
        ("first_of = [\"callee\"]", "first_of = \"callee\"", "`first_of`"),
    ] {
        faults.push((swapped(&sound, from, to), vec![key]));
    }
    expect_faults(&sound, &faults);
}

// behavior-alpha-14-structure: A key of a `[[resource]]` entry with a value of the wrong TOML type is a reading error
#[test]
fn a_resource_value_of_the_wrong_type_is_a_reading_error() {
    let separators = "separators = [\":\"]\n";
    let over_code = entry("resource", &[RESOURCE_KIND, EDGE, RESOURCE_SELECT, RESOURCE_NAME, separators]);
    let mut faults = Vec::new();
    for (line, faulty, key) in [
        (RESOURCE_KIND, "kind = 3\n", "`kind`"),
        (EDGE, "edge = 1\n", "`edge`"),
        (RESOURCE_SELECT, "select = \"call\"\n", "`select`"),
        (RESOURCE_SELECT, "select = [{ call = { method = 1 } }]\n", "`method`"),
        (RESOURCE_NAME, "name = 1\n", "`name`"),
        (separators, "separators = 3\n", "`separators`"),
        (separators, "separators = [1]\n", "`separators`"),
    ] {
        faults.push((swapped(&over_code, line, faulty), vec![key]));
    }
    expect_faults(&over_code, &faults);

    let over_files = entry("resource", &[RESOURCE_KIND, EDGE, RESOURCE_FILES, KEYS]);
    expect_faults(
        &over_files,
        &[
            (swapped(&over_files, RESOURCE_FILES, "files = 3\n"), vec!["`files`"]),
            (swapped(&over_files, KEYS, "keys = 1\n"), vec!["`keys`"]),
        ],
    );
}

// behavior-alpha-14-structure: A key of a `[[reads]]` entry with a value of the wrong TOML type is a reading error
#[test]
fn a_reads_value_of_the_wrong_type_is_a_reading_error() {
    let sound = entry("reads", &[READS_FILES, READS_BY]);
    expect_faults(
        &sound,
        &[
            (entry("reads", &["files = 3\n", READS_BY]), vec!["`files`"]),
            (entry("reads", &["files = [\"desk/templates/**\"]\n", READS_BY]), vec!["`files`"]),
            (entry("reads", &[READS_FILES, "by = 1\n"]), vec!["`by`"]),
        ],
    );
}

// Keys that stand or fall together

// behavior-alpha-14-structure: A `[[resource]]` entry with both `select` and `files`, or with neither, is a reading error
#[test]
fn a_resource_finder_takes_exactly_one_of_select_and_files() {
    let words = vec!["`select`", "`files`"];
    expect_faults(
        &entry("resource", &[RESOURCE_KIND, EDGE, RESOURCE_SELECT, RESOURCE_NAME]),
        &[
            (
                entry("resource", &[RESOURCE_KIND, EDGE, RESOURCE_SELECT, RESOURCE_NAME, RESOURCE_FILES, KEYS]),
                words.clone(),
            ),
            (entry("resource", &[RESOURCE_KIND, EDGE]), words.clone()),
        ],
    );
}

// behavior-alpha-14-structure: A `reference` verdict with no `from` or no `to` is a reading error
#[test]
fn a_reference_verdict_with_no_from_or_no_to_is_a_reading_error() {
    let mut faults = Vec::new();
    for key in ["forbidden", "required", "allowed"] {
        faults.push((verdict_rule(&format!("{key} = {{ reference = {{ to = {{ role = \"shared\" }} }} }}\n")), vec!["`from`"]));
        faults.push((verdict_rule(&format!("{key} = {{ reference = {{ from = {{ kind = \"desk\" }} }} }}\n")), vec!["`to`"]));
    }
    expect_faults(&verdict_rule(REQUIRED), &faults);
}

// behavior-alpha-14-structure: An `allowed` verdict over a fact with no `column` or no `values` is a reading error
#[test]
fn an_allowed_verdict_over_a_fact_with_no_column_or_no_values_is_a_reading_error() {
    let column = "column = \"package\", ";
    let values = "values = [\"MediatR\"], ";
    let over = |keys: &str| verdict_rule(&format!("allowed = {{ fact = \"package\", {keys}where = [{{ project = \"Desk.Tests\" }}] }}\n"));
    expect_faults(
        &over(&format!("{column}{values}")),
        &[(over(values), vec!["`column`"]), (over(column), vec!["`values`"])],
    );
}

// behavior-alpha-14-structure: A verdict with both `reference` and `fact` is a reading error
#[test]
fn a_verdict_with_both_forms_is_a_reading_error() {
    let reference = "reference = { from = { kind = \"desk\" }, to = { role = \"shared\" } }";
    let faults: Vec<(String, Vec<&str>)> = ["forbidden", "required", "allowed"]
        .iter()
        .map(|key| {
            let verdict = format!("{key} = {{ {reference}, fact = \"low_level_http\" }}\n");
            (verdict_rule(&verdict), vec!["`reference`", "`fact`"])
        })
        .collect();
    expect_faults(&verdict_rule(FORBIDDEN), &faults);
}

// behavior-alpha-14-structure: A selection form without its required key, such as `creation` or `argument` with no `type`, `declaration` with no `implements`, `statements` with no `in_method` or `members` with no `of_type_named`, is a reading error
#[test]
fn a_selection_form_without_its_required_key_is_a_reading_error() {
    let sound = entry("fact", &[FACT_NAME, EVERY_SELECTION_KEY, COLUMNS]);
    let mut faults = Vec::new();
    for (select, key) in [
        ("{ creation = {} }", "`type`"),
        ("{ argument = {} }", "`type`"),
        ("{ argument = { callee_outside_repository = true } }", "`type`"),
        ("{ declaration = {} }", "`implements`"),
        ("{ statements = {} }", "`in_method`"),
        ("{ statements = { in_role = \"setup\" } }", "`in_method`"),
        ("{ members = {} }", "`of_type_named`"),
        ("{ members = { nested_in_kind = \"desk\" } }", "`of_type_named`"),
        ("{ call = {} }, { creation = {} }", "`type`"),
    ] {
        faults.push((selecting(select), vec![key]));
    }
    faults.push((
        entry("resource", &[RESOURCE_KIND, EDGE, "select = [{ creation = {} }]\n", RESOURCE_NAME]),
        vec!["`type`"],
    ));
    expect_faults(&sound, &faults);
}

// behavior-alpha-14-structure: A value form with `reads` and no `call_on` is a reading error
#[test]
fn a_value_form_with_reads_and_no_call_on_is_a_reading_error() {
    let columns = |sent: &str| format!("columns = {{ api = \"callee\", sent = {sent} }}\n");
    let with = columns("{ call_on = \"Desk.IServices\", reads = [\"api\"] }");
    let without = columns("{ reads = [\"api\"] }");
    let in_first_of = columns("{ first_of = [\"callee\", { reads = [\"api\"] }] }");
    expect_faults(
        &entry("fact", &[FACT_NAME, SELECT, &with]),
        &[
            (entry("fact", &[FACT_NAME, SELECT, &without]), vec!["`call_on`"]),
            (entry("fact", &[FACT_NAME, SELECT, &in_first_of]), vec!["`call_on`"]),
        ],
    );
}

// Values outside their list

// behavior-alpha-14-structure: An `edge` of a `[[resource]]` entry other than `defines` or `uses` is a reading error
#[test]
fn an_edge_other_than_defines_or_uses_is_a_reading_error() {
    let with = |edge: &str| entry("resource", &[RESOURCE_KIND, &format!("edge = \"{edge}\"\n"), RESOURCE_FILES, KEYS]);
    clean_desk(&with("defines"));
    expect_faults(
        &with("uses"),
        &[(with("reads"), vec!["`edge`"]), (with("define"), vec!["`edge`"]), (with("Uses"), vec!["`edge`"])],
    );
}

// behavior-alpha-14-structure: An `address` of a `[[need]]` entry other than `path`, `glob` or `regex` is a reading error
#[test]
fn an_address_other_than_path_glob_or_regex_is_a_reading_error() {
    let with = |address: &str| entry("need", &[NEED_NAME, RECEIVER, &format!("address = \"{address}\"\n")]);
    clean_desk(&with("glob"));
    clean_desk(&with("regex"));
    expect_faults(
        &with("path"),
        &[(with("url"), vec!["`address`"]), (with("Path"), vec!["`address`"]), (with("regexp"), vec!["`address`"])],
    );
}

// Fact names across the files of a structure profile

// behavior-alpha-14-structure: Two `[[fact]]` entries with one name in one structure profile, in one file or in two, are a reading error
#[test]
fn a_fact_name_twice_in_one_structure_profile_is_a_reading_error() {
    let first: &[&str] = &[FACT_NAME, SELECT, COLUMNS];
    let other: &[&str] = &["name = \"raw_sockets\"\n", SELECT, COLUMNS];
    expect_fault(&entries("fact", &[first, other]), &entries("fact", &[first, first]), &["`low_level_http`"]);

    let own = format!("include = [\"{CONCERN}\"]\n{}", entry("fact", first));
    let concern = |lines: &[&str]| format!("[[fact]]\n{}", lines.concat());
    let repo = desk_with_files(&own, &[(CONCERN, concern(other).as_str())]);
    read_clean(&repo);
    repo.write(CONCERN, &concern(first));
    expect_error_in_one_of(&repo, [PROFILE, CONCERN], "`low_level_http`");

    // Each area has its own structure profile, so both may declare the fact.
    let area = |rule_id: &str| format!("{}{}", entry("fact", first), warn_table(rule_id));
    let workspace = two_profiles(&area("api-slices-stand-alone"), &area("worker-slices-stand-alone"), &[]);
    read_clean(&workspace.model);
}

// Columns that a fact does not have

/// A rule with this verdict beside the declared fact `low_level_http`, whose `columns` hold `api`.
fn verdict_over_declared(verdict: &str) -> String {
    format!("{}\n[[fact]]\n{FACT_NAME}{SELECT}{COLUMNS}", verdict_rule(verdict))
}

fn testing(fact: &str, conditions: &str) -> String {
    format!("forbidden = {{ fact = \"{fact}\", where = [{conditions}] }}\n")
}

// behavior-alpha-14-structure: A test in `where` of a column that the fact does not have, a built-in fact or a declared one, is a reading error
#[test]
fn a_test_of_a_column_that_a_built_in_fact_does_not_have_is_a_reading_error() {
    for (fact, every_column, absent) in [
        (
            "file_units",
            "{ file = \"**/*.cs\", units = { above = 1 }, roles = \"test\" }",
            // The second is a column of another built-in fact, and the last stands beside a sound
            // table.
            vec![("{ fiel = \"**/*.cs\" }", "fiel"), ("{ project = \"Desk.Tests\" }", "project"), ("{ file = \"**/*.cs\" }, { unit = \"Desk.Loan\" }", "unit")],
        ),
        (
            "package",
            "{ project = \"Desk.Tests\", package = \"MediatR\" }",
            vec![("{ pakage = \"MediatR\" }", "pakage"), ("{ package = \"MediatR\", roles = \"test\" }", "roles")],
        ),
        (
            "link",
            "{ kind = \"route\", address = \"GET /loans\", from_component = \"desk\", from_side = \"browser\", to_component = \"desk\", to_side = \"server\" }",
            vec![("{ from_componnet = \"desk\" }", "from_componnet"), ("{ name = \"desk\" }", "name")],
        ),
        (
            "resource",
            "{ kind = \"setting\", name = \"Desk:Limit\", area = \"all\", unit = \"Desk.Loan\", edge = \"uses\" }",
            vec![("{ egde = \"uses\" }", "egde"), ("{ address = \"Desk:Limit\" }", "address")],
        ),
    ] {
        let faults: Vec<(String, Vec<&str>)> = absent
            .iter()
            .map(|(conditions, column)| (verdict_rule(&testing(fact, conditions)), vec![*column]))
            .collect();
        expect_faults(&verdict_rule(&testing(fact, every_column)), &faults);
    }
}

// behavior-alpha-14-structure: A test in `where` of a column that the fact does not have, a built-in fact or a declared one, is a reading error
#[test]
fn a_test_of_a_column_that_a_declared_fact_does_not_have_is_a_reading_error() {
    let faults: Vec<(String, Vec<&str>)> = [
        ("{ apy = \"Send\" }", "apy"),
        ("{ units = { above = 1 } }", "units"),
        ("{ api = \"Send\", line = 3 }", "line"),
        ("{ api = \"Send\" }, { rout = { glob = \"/loans\" } }", "rout"),
    ]
    .iter()
    .map(|(conditions, column)| (verdict_over_declared(&testing("low_level_http", conditions)), vec![*column]))
    .collect();
    expect_faults(&verdict_over_declared(&testing("low_level_http", "{ api = \"Send\" }")), &faults);
}

// behavior-alpha-14-structure: A test in `where` of a column that the fact does not have, a built-in fact or a declared one, is a reading error
// behavior-alpha-14-structure: A `column` of an `allowed` verdict that the fact does not have is a reading error
#[test]
fn the_columns_of_a_fact_that_another_file_declares_are_known_to_a_rule() {
    let declared = format!("[[fact]]\n{FACT_NAME}{SELECT}{COLUMNS}");
    let ruled = |verdict: &str| format!("[[rule]]\n{ID}{SAYS}{verdict}\n");
    let over = |column: &str| testing("low_level_http", &format!("{{ {column} = \"Send\" }}"));
    let allowed = |column: &str| format!("allowed = {{ fact = \"low_level_http\", column = \"{column}\", values = [\"Send\"] }}\n");
    let own = format!("include = [\"{CONCERN}\"]\n{KIND}");

    for (sound, faulty) in [(over("api"), over("apy")), (allowed("api"), allowed("apy"))] {
        for rule_in_concern in [true, false] {
            let files = |verdict: &str| {
                if rule_in_concern {
                    (format!("{own}\n{declared}"), ruled(verdict))
                } else {
                    (format!("{own}\n{}", ruled(verdict)), declared.clone())
                }
            };
            let (profile, concern) = files(&sound);
            let repo = desk_with_files(&profile, &[(CONCERN, concern.as_str())]);
            read_clean(&repo);
            let (profile, concern) = files(&faulty);
            repo.write(PROFILE, &profile);
            repo.write(CONCERN, &concern);
            expect_error_in_one_of(&repo, [PROFILE, CONCERN], "apy");
        }
    }
}

// behavior-alpha-14-structure: A `column` of an `allowed` verdict that the fact does not have is a reading error
#[test]
fn a_column_of_an_allowed_verdict_that_the_fact_does_not_have_is_a_reading_error() {
    let allowed = |fact: &str, column: &str| format!("allowed = {{ fact = \"{fact}\", column = \"{column}\", values = [\"MediatR\"] }}\n");
    for (fact, columns, absent) in [
        ("file_units", vec!["file", "units", "roles"], vec!["fiel", "package"]),
        ("package", vec!["project", "package"], vec!["pakage", "file"]),
        ("link", vec!["kind", "address", "from_component", "from_side", "to_component", "to_side"], vec!["adress", "unit"]),
        ("resource", vec!["kind", "name", "area", "unit", "edge"], vec!["egde", "project"]),
        ("low_level_http", vec!["api", "unit", "file"], vec!["apy", "line"]),
    ] {
        for column in &columns {
            clean_desk(&verdict_over_declared(&allowed(fact, column)));
        }
        let faults: Vec<(String, Vec<&str>)> = absent
            .iter()
            .map(|column| (verdict_over_declared(&allowed(fact, column)), vec![*column]))
            .collect();
        expect_faults(&verdict_over_declared(&allowed(fact, columns[0])), &faults);
    }
}

// Keys of the other form of a verdict

// behavior-alpha-14-structure: A `reference` verdict that holds `in_roles`, `where`, `column` or `values` is a reading error
#[test]
fn a_reference_verdict_with_a_key_of_the_fact_form_is_a_reading_error() {
    let reference = "reference = { from = { kind = \"desk\" }, to = { role = \"shared\" } }";
    let mut faults = Vec::new();
    for key in ["forbidden", "required", "allowed"] {
        for (more, word) in [
            ("in_roles = [\"test\"]", "`in_roles`"),
            ("where = [{ file = \"**/*.cs\" }]", "`where`"),
            ("column = \"package\"", "`column`"),
            ("values = [\"MediatR\"]", "`values`"),
        ] {
            faults.push((verdict_rule(&format!("{key} = {{ {reference}, {more} }}\n")), vec![word]));
        }
    }
    expect_faults(&verdict_rule(&format!("forbidden = {{ {reference} }}\n")), &faults);
}

// behavior-alpha-14-structure: A `fact` verdict that holds `from` or `to` is a reading error
#[test]
fn a_fact_verdict_with_a_key_of_the_reference_form_is_a_reading_error() {
    let fact = "fact = \"package\", column = \"package\", values = [\"MediatR\"]";
    let mut faults = Vec::new();
    for key in ["forbidden", "required", "allowed"] {
        for (more, word) in [
            ("from = { kind = \"desk\" }", "`from`"),
            ("to = { role = \"shared\" }", "`to`"),
            ("to = [{ role = \"shared\" }]", "`to`"),
        ] {
            faults.push((verdict_rule(&format!("{key} = {{ {fact}, {more} }}\n")), vec![word]));
        }
    }
    expect_faults(&verdict_rule(&format!("allowed = {{ {fact} }}\n")), &faults);
}

// Two forms or tests where one stands

// behavior-alpha-14-structure: A selection with two forms, such as `call` and `creation`, is a reading error
#[test]
fn a_selection_with_two_forms_is_a_reading_error() {
    let call = "call = { method = [\"Connect\"] }";
    let creation = "creation = { type = [\"System.Net.Sockets.Socket\"] }";
    let declaration = "declaration = { implements = [\"Desk.IEndpoint\"] }";
    let argument = "argument = { type = [\"System.Type\"] }";
    let statements = "statements = { in_method = \"Register\" }";
    let members = "members = { of_type_named = \"Request\" }";
    let sound = selecting(&format!("{{ {call} }}, {{ {creation} }}"));
    let mut faults = Vec::new();
    for (first, second, words) in [
        (call, creation, ["`call`", "`creation`"]),
        (declaration, argument, ["`declaration`", "`argument`"]),
        (statements, members, ["`statements`", "`members`"]),
    ] {
        faults.push((selecting(&format!("{{ {first}, {second} }}")), words.to_vec()));
    }
    faults.push((selecting(&format!("{{ {members} }}, {{ {call}, {creation} }}")), vec!["`call`", "`creation`"]));
    faults.push((
        entry("resource", &[RESOURCE_KIND, EDGE, &format!("select = [{{ {call}, {creation} }}]\n"), RESOURCE_NAME]),
        vec!["`call`", "`creation`"],
    ));
    expect_faults(&sound, &faults);
}

// behavior-alpha-14-structure: A column with two value forms is a reading error
#[test]
fn a_column_with_two_value_forms_is_a_reading_error() {
    let sent = |form: &str| entry("fact", &[FACT_NAME, SELECT, &format!("columns = {{ api = \"callee\", sent = {form} }}\n")]);
    let first_of = "first_of = [\"callee\"]";
    let call_on = "call_on = \"Desk.IServices\"";
    let declared_at = "declared_at = \"api\"";
    for form in [first_of, call_on, declared_at] {
        clean_desk(&sent(&format!("{{ {form} }}")));
    }
    let mut faults = Vec::new();
    for (first, second, words) in [
        (first_of, call_on, ["`first_of`", "`call_on`"]),
        (first_of, declared_at, ["`first_of`", "`declared_at`"]),
        (call_on, declared_at, ["`call_on`", "`declared_at`"]),
    ] {
        faults.push((sent(&format!("{{ {first}, {second} }}")), words.to_vec()));
    }
    faults.push((
        sent(&format!("{{ first_of = [\"callee\", {{ {call_on}, {declared_at} }}] }}")),
        vec!["`call_on`", "`declared_at`"],
    ));
    expect_faults(&sent(&format!("{{ {call_on}, reads = [\"api\"] }}")), &faults);
}

// behavior-alpha-14-structure: A column with two tests in one table of `where`, such as `glob` and `not_in`, is a reading error
#[test]
fn a_column_with_two_tests_in_one_table_is_a_reading_error() {
    let over = |conditions: &str| verdict_rule(&testing("file_units", conditions));
    // One test of each column in a table, and two tests of one column in two tables.
    let sound = over("{ file = { glob = \"**/*.cs\" }, roles = { not_in = [\"test\"] } }, { file = { not_in = [\"desk/Program.cs\"] } }");
    let mut faults = Vec::new();
    for (conditions, words) in [
        ("{ file = { glob = \"**/*.cs\", not_in = [\"desk/Program.cs\"] } }", vec!["`glob`", "`not_in`"]),
        ("{ roles = { in = [\"test\"], not_in = [\"apparatus\"] } }", vec!["`in`", "`not_in`"]),
        ("{ file = { in = [\"desk/Program.cs\"], glob = \"**/*.cs\" } }", vec!["`in`", "`glob`"]),
        ("{ file = { glob = \"**/*.cs\", outside_folder_of_file = true } }", vec!["`glob`", "`outside_folder_of_file`"]),
        ("{ units = { above = 1, in = [2] } }", vec!["`above`", "`in`"]),
        ("{ units = { below = 3, not_in = [2] } }", vec!["`below`", "`not_in`"]),
        ("{ units = { above = 1, below = 3, not_in = [2] } }", vec!["`not_in`"]),
        ("{ roles = \"test\" }, { file = { glob = \"**/*.cs\", not_in = [\"desk/Program.cs\"] } }", vec!["`glob`", "`not_in`"]),
    ] {
        faults.push((over(conditions), words));
    }
    expect_faults(&sound, &faults);
}

// behavior-alpha-14-structure: `above` with `below` on one column is one test, a range, and is read with no reading error
#[test]
fn above_with_below_on_one_column_is_a_range_and_is_read() {
    clean_desk(&verdict_rule(&testing("file_units", "{ units = { above = 1, below = 5 } }")));
    clean_desk(&verdict_rule(&testing("file_units", "{ file = \"**/*.cs\", units = { below = 5.5, above = 0.5 } }")));
    clean_desk(&verdict_over_declared(&testing("low_level_http", "{ api = { above = 1, below = 5 } }")));
}

// The columns that every declared fact has

// behavior-alpha-14-structure: A test in `where` of `unit` or `file` over a declared fact is read with no reading error
#[test]
fn a_test_of_unit_or_file_over_a_declared_fact_is_read() {
    for conditions in [
        "{ unit = \"Desk.Loan\" }",
        "{ file = { glob = \"desk/infra/**\" } }",
        "{ unit = { in = [\"Desk.Loan\"] }, file = { outside_folder_of_file = true } }",
        "{ api = \"Send\", file = \"desk/Program.cs\" }, { unit = { not_in = [\"Desk.Loan\"] } }",
    ] {
        clean_desk(&verdict_over_declared(&testing("low_level_http", conditions)));
    }
}

// behavior-alpha-14-structure: A test in `where` of `line` over a declared fact is a reading error
#[test]
fn a_test_of_line_over_a_declared_fact_is_a_reading_error() {
    let faults: Vec<(String, Vec<&str>)> = [
        "{ line = 3 }",
        "{ line = { above = 1, below = 5 } }",
        "{ file = \"desk/Program.cs\", line = { in = [3] } }",
        "{ api = \"Send\" }, { line = 3 }",
    ]
    .iter()
    .map(|conditions| (verdict_over_declared(&testing("low_level_http", conditions)), vec!["line"]))
    .collect();
    expect_faults(&verdict_over_declared(&testing("low_level_http", "{ file = \"desk/Program.cs\" }")), &faults);
}

// A fact that does not exist

// behavior-alpha-14-structure: A verdict whose `fact` names neither a declared fact nor a built-in fact is a reading error
#[test]
fn a_verdict_over_a_fact_that_does_not_exist_is_a_reading_error() {
    for built_in in ["file_units", "package", "link", "resource"] {
        clean_desk(&verdict_rule(&format!("forbidden = {{ fact = \"{built_in}\" }}\n")));
    }
    let faults: Vec<(String, Vec<&str>)> = [
        "forbidden = { fact = \"low_level_htp\" }\n",
        "required = { fact = \"low_level_htp\", where = [{ api = \"Send\" }] }\n",
        "allowed = { fact = \"low_level_htp\", column = \"api\", values = [\"Send\"] }\n",
    ]
    .iter()
    .map(|verdict| (verdict_over_declared(verdict), vec!["low_level_htp"]))
    .collect();
    expect_faults(&verdict_over_declared("forbidden = { fact = \"low_level_http\" }\n"), &faults);
}

// behavior-alpha-14-structure: A verdict whose `fact` names neither a declared fact nor a built-in fact is a reading error
#[test]
fn a_fact_that_only_another_structure_profile_declares_is_a_reading_error() {
    let ruled = |id: &str, fact: &str| format!("{KIND}\n[[rule]]\nid = \"{id}\"\n{SAYS}forbidden = {{ fact = \"{fact}\" }}\n");
    let api = format!("{}\n[[fact]]\n{FACT_NAME}{SELECT}{COLUMNS}", ruled("api-opens-no-socket", "low_level_http"));
    let workspace = two_profiles(&api, &ruled("worker-units-stand-alone", "package"), &[]);
    read_clean(&workspace.model);
    workspace.model.write("azimuth/structure/worker.toml", &ruled("worker-units-stand-alone", "low_level_http"));
    workspace.model.expect_reading_error_naming("azimuth/structure/worker.toml", &["low_level_http"]);
}

// Unknown keys inside a value-form table

// behavior-alpha-14-structure: An unknown key inside a value-form table, such as `reads` beside `first_of`, is a reading error
#[test]
fn an_unknown_key_inside_a_value_form_table_is_a_reading_error() {
    let with_sent = |sent: &str| entry("fact", &[FACT_NAME, SELECT, &format!("columns = {{ api = \"callee\", sent = {sent} }}\n")]);
    let first_of = "first_of = [\"callee\"]";
    let call_on = "call_on = \"Desk.IServices\", reads = [\"api\"]";
    let declared_at = "declared_at = \"api\"";
    for form in [first_of, declared_at] {
        clean_desk(&with_sent(&format!("{{ {form} }}")));
    }
    let mut faults = Vec::new();
    for (form, foreign, word) in [
        (first_of, "reads = [\"api\"]", "`reads`"),
        (declared_at, "reads = [\"api\"]", "`reads`"),
        (first_of, "shelf_mark = 1", "shelf_mark"),
        (call_on, "shelf_mark = 1", "shelf_mark"),
        (declared_at, "shelf_mark = 1", "shelf_mark"),
    ] {
        faults.push((with_sent(&format!("{{ {form}, {foreign} }}")), vec![word]));
        faults.push((with_sent(&format!("{{ first_of = [\"callee\", {{ {form}, {foreign} }}] }}")), vec![word]));
    }
    expect_faults(&with_sent(&format!("{{ {call_on} }}")), &faults);
}

// An `applies_to` that names nothing of the area

const CONCERN_KIND: &str = "[[kind]]\nname = \"hold-slice\"\nrole = \"operation\"\nmatch = { path = \"holds/{Name}.txt\" }\nunit_name = \"{Name}\"\n";
const WORKER_KIND: &str = "[[kind]]\nname = \"settlement-job\"\nrole = \"operation\"\nmatch = { path = \"worker/{Name}.txt\" }\nunit_name = \"{Name}\"\n";

fn applying(id: &str, value: &str) -> String {
    format!("{}applies_to = {value}\n", warn_table(id))
}

/// The desk with a concern file that declares the kind `hold-slice`. Both files hold one rule, and
/// the profile has these `managed` folders.
fn desk_applying(managed: &str, profile_value: &str, concern_value: &str) -> (String, String) {
    let profile = format!(
        "managed = {managed}\ninclude = [\"{CONCERN}\"]\n\n{KIND}{}",
        applying("desk-rule", profile_value)
    );
    let concern = format!("{CONCERN_KIND}{}", applying("concern-rule", concern_value));
    (profile, concern)
}

/// The sound pair of values is read. Then one rule at a time takes a faulty value, and the reading
/// error stands in the file of that rule and holds the word.
fn expect_applies_to_faults(managed: &str, sound: (&str, &str), faults: &[(&str, &str)]) {
    let (profile, concern) = desk_applying(managed, sound.0, sound.1);
    let repo = desk_with_files(&profile, &[(CONCERN, concern.as_str())]);
    read_clean(&repo);
    for (faulty, word) in faults {
        let (faulty_profile, _) = desk_applying(managed, faulty, sound.1);
        repo.write(PROFILE, &faulty_profile);
        repo.expect_reading_error_naming(PROFILE, &[word]);

        let (_, faulty_concern) = desk_applying(managed, sound.0, faulty);
        repo.write(PROFILE, &profile);
        repo.write(CONCERN, &faulty_concern);
        repo.expect_reading_error_naming(CONCERN, &[word]);
        repo.write(CONCERN, &concern);
    }
}

// behavior-alpha-14-structure: An `applies_to` that names a kind the structure profile does not have is a reading error
#[test]
fn an_applies_to_with_a_kind_that_the_profile_does_not_have_is_a_reading_error() {
    // The rule of the profile names a kind of the concern file, and the other way round.
    expect_applies_to_faults(
        "[]",
        ("{ kind = \"hold-slice\" }", "{ kind = [\"desk\", \"hold-slice\"] }"),
        &[
            ("{ kind = \"slcie\" }", "slcie"),
            ("{ kind = [\"desk\", \"slcie\"] }", "slcie"),
            ("{ role = \"operation\", kind = \"slcie\" }", "slcie"),
        ],
    );

    let review = |kind: &str| rule(&[ID, SAYS, REVIEW, AUTHOR_GUIDE, REVIEWER_GUIDE, &format!("applies_to = {{ kind = \"{kind}\" }}\n")]);
    expect_fault(&review("desk"), &review("slcie"), &["slcie"]);

    // A kind of the structure profile of another area is no kind of this one.
    let api = format!("{KIND}{}", applying("api-rule", "{ kind = \"desk\" }"));
    let worker = |kind: &str| format!("{WORKER_KIND}{}", applying("worker-rule", &format!("{{ kind = \"{kind}\" }}")));
    let workspace = two_profiles(&api, &worker("settlement-job"), &[]);
    read_clean(&workspace.model);
    workspace.model.write("azimuth/structure/worker.toml", &worker("desk"));
    workspace.model.expect_reading_error_naming("azimuth/structure/worker.toml", &["desk"]);
}

// behavior-alpha-14-structure: An `applies_to` that names a role other than the eight is a reading error
#[test]
fn an_applies_to_with_a_role_other_than_the_eight_is_a_reading_error() {
    let every_role = "{ role = [\"operation\", \"shared\", \"private\", \"global\", \"setup\", \"test\", \"apparatus\", \"other\"] }";
    expect_applies_to_faults(
        "[]",
        (every_role, every_role),
        &[
            ("{ role = \"tset\" }", "tset"),
            ("{ role = \"Test\" }", "Test"),
            ("{ role = [\"test\", \"tset\"] }", "tset"),
            ("{ kind = \"desk\", role = \"helper\" }", "helper"),
            // A name of a kind is no role.
            ("{ role = \"hold-slice\" }", "hold-slice"),
        ],
    );

    let review = |role: &str| rule(&[ID, SAYS, REVIEW, AUTHOR_GUIDE, REVIEWER_GUIDE, &format!("applies_to = {{ role = \"{role}\" }}\n")]);
    expect_fault(&review("test"), &review("tset"), &["tset"]);
}

// behavior-alpha-14-structure: An `applies_to` that names a folder that is not managed is a reading error
#[test]
fn an_applies_to_with_a_folder_that_is_not_managed_is_a_reading_error() {
    // A folder inside a managed folder is managed, a trailing slash is ignored, and the folder
    // does not have to exist.
    for (folders, folder) in [
        ("[\"desk\"]", "desk/returns"),
        ("[\".\"]", "desk"),
        ("[\".\"]", "desk/returns"),
        ("[\"desk\"]", "desk/"),
        ("[\"desk\"]", "desk/returns/"),
        ("[\"desk\"]", "desk/never-written"),
    ] {
        let value = format!("{{ folder = \"{folder}\" }}");
        let (profile, concern) = desk_applying(folders, &value, &value);
        read_clean(&desk_with_files(&profile, &[(CONCERN, concern.as_str())]));
    }

    // A concern file holds no `managed`, so its rules name the folders of the structure profile.
    expect_applies_to_faults(
        "[\"desk\", \"holds/open\"]",
        ("{ folder = \"holds/open\" }", "{ folder = [\"desk\", \"holds/open\"] }"),
        &[
            ("{ folder = \"shelves\" }", "shelves"),
            ("{ folder = [\"desk\", \"shelves\"] }", "shelves"),
            ("{ kind = \"desk\", folder = \"shelves\" }", "shelves"),
            // Only a part of `holds` is managed.
            ("{ folder = \"holds\" }", "holds"),
            // A name that only starts like a managed folder lies outside it.
            ("{ folder = \"deskside\" }", "deskside"),
        ],
    );

    let applies_to = "applies_to = { folder = \"shelves\" }\n";
    let managed = |folders: &str, rule: &str| format!("managed = {folders}\n\n{rule}");
    for rule in [
        rule(&[ID, SAYS, WARN, FORBIDDEN, applies_to]),
        rule(&[ID, SAYS, REVIEW, AUTHOR_GUIDE, REVIEWER_GUIDE, applies_to]),
    ] {
        // With no `managed`, no folder is managed.
        expect_fault(&managed("[\"shelves\"]", &rule), &rule, &["shelves"]);
    }

    // A folder that only the structure profile of another area manages is not managed here.
    let api = format!("managed = [\"api\"]\n\n{KIND}{}", applying("api-rule", "{ folder = \"api\" }"));
    let worker = |folder: &str| {
        format!("managed = [\"worker\"]\n\n{WORKER_KIND}{}", applying("worker-rule", &format!("{{ folder = \"{folder}\" }}")))
    };
    let workspace = two_profiles(&api, &worker("worker"), &[]);
    read_clean(&workspace.model);
    workspace.model.write("azimuth/structure/worker.toml", &worker("api"));
    workspace.model.expect_reading_error_naming("azimuth/structure/worker.toml", &["api"]);
}
