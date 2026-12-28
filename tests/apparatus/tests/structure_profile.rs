//! The behaviors of step 12 of docs/increments/alpha-14-structure.md: the structure profile file,
//! its attachment to an area and its kinds. The example is the sample's library desk, whose one
//! area `all` belongs to the component `desk`.
//!
//! A test of a reading error first reads the same repository without the fault, so that it cannot
//! pass because the profile is refused for another reason.

use azimuth_tests::*;

const PROFILE: &str = "azimuth/structure/desk.toml";
const CONCERN: &str = "azimuth/structure/slices.toml";
const SECOND_CONCERN: &str = "azimuth/structure/validation.toml";
const COMPONENT: &str = "\n[[component]]\nname = \"desk\"\nareas = [\"all\"]\n";
const MOUNTS: &str = "mounts = [\".\"]\n";

const PLAIN: &str = "[[kind]]\nname = \"desk\"\nrole = \"operation\"\nmatch = { path = \"desk/{Name}.txt\" }\nunit_name = \"{Name}\"\n";

fn kind(name: &str, role: &str, more: &str) -> String {
    format!("\n[[kind]]\nname = \"{name}\"\nrole = \"{role}\"\nmatch = {{ path = \"desk/{name}/{{Name}}.cs\" }}\nunit_name = \"{{Name}}\"\n{more}")
}

fn rule(id: &str, more: &str) -> String {
    format!(
        "\n[[rule]]\nid = \"{id}\"\nsays = \"A desk unit does not use another desk unit.\"\nforbidden = {{ reference = {{ from = {{ role = \"operation\" }}, to = {{ role = \"operation\" }} }} }}\n{more}"
    )
}

fn include(files: &[&str]) -> String {
    let files: Vec<String> = files.iter().map(|file| format!("\"{file}\"")).collect();
    format!("include = [{}]\n", files.join(", "))
}

fn name_profile(value: &str) -> String {
    format!("{MOUNTS}profile = {value}\n")
}

fn attach(repo: &Repo) {
    repo.replace(REPOSITORY_FILE, MOUNTS, &name_profile(&format!("\"{PROFILE}\"")));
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
    attach(&repo);
    repo.commit_all("a structure profile for the desk");
    repo
}

fn desk(profile: &str) -> Repo {
    desk_with_files(profile, &[])
}

fn expect_clean(repo: &Repo) {
    let findings = repo.lint_findings(0);
    assert!(findings.is_empty(), "{findings:#?}");
    repo.azimuth(&["status", "--json"]).expect_status(0);
}

fn clean_desk(profile: &str) -> Repo {
    let repo = desk(profile);
    expect_clean(&repo);
    repo
}

/// The sound profile is read, and the faulty one is a reading error in the profile.
fn expect_fault(sound: &str, faulty: &str, words: &[&str]) {
    let repo = clean_desk(sound);
    repo.write(PROFILE, faulty);
    repo.expect_reading_error_naming(PROFILE, words);
}

fn expect_concern_fault(faulty: &str, words: &[&str]) {
    let profile = format!("{}{PLAIN}", include(&[CONCERN]));
    let repo = desk_with_files(&profile, &[(CONCERN, "")]);
    expect_clean(&repo);
    repo.write(CONCERN, faulty);
    repo.expect_reading_error_naming(CONCERN, words);
}

/// One error that stands in one of the two files and holds the word.
fn expect_error_in_one_of(repo: &Repo, files: [&str; 2], word: &str) {
    let errors = repo.reading_errors();
    assert!(
        errors.iter().any(|error| {
            files.iter().any(|file| error["file"] == *file) && error["message"].as_str().is_some_and(|message| message.contains(word))
        }),
        "no error of {files:?} holds {word}: {errors:#?}"
    );
}

fn class_after(repo: &Repo, edit: impl FnOnce(&Repo)) -> String {
    repo.git(&["checkout", "--quiet", "-b", "change"]);
    edit(repo);
    let output = repo.azimuth(&["change", "diff", "--json"]);
    output.expect_status(0);
    let document = output.json();
    document["class"].as_str().unwrap_or_else(|| panic!("no class: {document:#}")).to_string()
}

fn sided_component(sides: &str) -> Repo {
    let repo = Repo::sample();
    repo.append(PROJECT_FILE, &format!("{COMPONENT}sides = [{sides}]\n"));
    repo.commit_all("a component with sides");
    repo
}

fn give_profile(repo: &Repo, profile: &str, files: &[(&str, &str)]) {
    repo.write(PROFILE, profile);
    for (path, text) in files {
        repo.write(path, text);
    }
    attach(repo);
    repo.commit_all("the structure profile of the desk");
}

fn expect_side_finding(repo: &Repo, side: &str) {
    let findings = repo.lint_findings(1);
    assert!(
        findings.iter().any(|finding| finding["message"].as_str().is_some_and(|message| message.contains(side))),
        "no finding names the side {side}: {findings:#?}"
    );
}

// The area and its profile

// behavior-alpha-14-structure: A `repository.toml` whose `[[area]]` names a structure profile file under `profile` is read with no reading error
#[test]
fn an_area_that_names_a_structure_profile_is_read() {
    clean_desk(PLAIN);
}

// behavior-alpha-14-structure: The `profile` path is read from the root of the repository whose `repository.toml` holds it, also in a code repository
#[test]
fn the_profile_path_starts_at_the_root_of_the_code_repository_that_names_it() {
    let workspace = Workspace::new();
    workspace.model.append(PROJECT_FILE, "\n[[component]]\nname = \"cli\"\nareas = [\"cli\"]\n");
    workspace.model.commit_all("the component of the cli");
    workspace.cli.write("cli/structure.toml", PLAIN);
    workspace.cli.replace(REPOSITORY_FILE, MOUNTS, &name_profile("\"cli/structure.toml\""));
    workspace.cli.commit_all("a structure profile for the cli");
    assert!(!workspace.model.path("cli/structure.toml").exists());
    workspace.cli.azimuth(&["lint"]).expect_status(0);
    workspace.cli.write("cli/structure.toml", &format!("colour = \"blue\"\n{PLAIN}"));
    workspace.cli.expect_reading_error_naming("cli/structure.toml", &["colour"]);
}

// behavior-alpha-14-structure: An area with no `profile` has no structure profile, and `azimuth lint` asks nothing of one
#[test]
fn lint_asks_nothing_of_an_area_with_no_profile() {
    let repo = sided_component("\"browser\"");
    repo.write(PROFILE, "this is = = not toml [\n");
    repo.commit_all("a file that no area names");
    expect_clean(&repo);
    give_profile(&repo, PLAIN, &[]);
    expect_side_finding(&repo, "browser");
}

// behavior-alpha-14-structure: Two components that list one area with a `profile` are a reading error
#[test]
fn two_components_of_an_area_with_a_profile_are_a_reading_error() {
    let repo = clean_desk(PLAIN);
    repo.append(PROJECT_FILE, "\n[[component]]\nname = \"counter\"\nareas = [\"all\"]\n");
    let messages = repo.reading_error_messages();
    assert!(messages.contains("all"), "{messages}");
}

// behavior-alpha-14-structure: An area with a `profile` that no component lists is a reading error
#[test]
fn an_area_with_a_profile_and_no_component_is_a_reading_error() {
    let repo = clean_desk(PLAIN);
    repo.replace(PROJECT_FILE, COMPONENT, "");
    let messages = repo.reading_error_messages();
    assert!(messages.contains("all") && messages.contains("component"), "{messages}");
}

// behavior-alpha-14-structure: A `profile` in `repository.toml` that is not a text is a reading error
#[test]
fn a_profile_that_is_not_a_text_is_a_reading_error() {
    for value in ["3".to_string(), format!("[\"{PROFILE}\"]")] {
        let repo = clean_desk(PLAIN);
        repo.replace(REPOSITORY_FILE, &format!("profile = \"{PROFILE}\""), &format!("profile = {value}"));
        repo.expect_reading_error_naming(REPOSITORY_FILE, &["profile"]);
    }
}

// behavior-alpha-14-structure: A `profile` in `repository.toml` that names no file is a reading error
#[test]
fn a_profile_that_names_no_file_is_a_reading_error() {
    let repo = clean_desk(PLAIN);
    repo.remove(PROFILE);
    repo.expect_reading_error_naming(REPOSITORY_FILE, &["profile"]);
}

// The class of a change

// behavior-alpha-14-structure: Adding `profile` to an area of `repository.toml` is a change of class D in `azimuth change diff`
#[test]
fn adding_a_profile_to_an_area_is_class_d() {
    let repo = Repo::sample();
    repo.append(PROJECT_FILE, COMPONENT);
    repo.write(PROFILE, PLAIN);
    repo.commit_all("a profile file that no area names yet");
    assert_eq!(class_after(&repo, attach), "D");
}

// behavior-alpha-14-structure: An edit of a structure profile file is a change of class C in `azimuth change diff`
#[test]
fn an_edit_of_a_structure_profile_is_class_c() {
    let repo = desk(PLAIN);
    assert_eq!(class_after(&repo, |repo| repo.append(PROFILE, "# a comment is a change too\n")), "C");
}

// behavior-alpha-14-structure: An edit of a file in the folder that a rule's `planted` names is a change of class C
#[test]
fn an_edit_of_a_planted_case_is_class_c() {
    let own = rule("own-rule", "planted = \"planted/own-rule\"\n");
    let concern = rule("concern-rule", "planted = \"planted/concern-rule\"\n");
    for case in ["planted/own-rule/case.txt", "planted/concern-rule/case.txt"] {
        let repo = desk_with_files(
            &format!("{}{PLAIN}{own}", include(&[CONCERN])),
            &[
                (CONCERN, concern.as_str()),
                ("planted/own-rule/case.txt", "// azimuth-planted path=desk/own-case.txt\n"),
                ("planted/concern-rule/case.txt", "// azimuth-planted path=desk/concern-case.txt\n"),
            ],
        );
        assert_eq!(class_after(&repo, |repo| repo.append(case, "one more line\n")), "C", "{case}");
    }
}

// behavior-alpha-14-structure: An edit of a concern file is a change of class C in `azimuth change diff`
#[test]
fn an_edit_of_a_concern_file_is_class_c() {
    let concern = kind("slice", "operation", "");
    let repo = desk_with_files(&format!("{}{PLAIN}", include(&[CONCERN])), &[(CONCERN, concern.as_str())]);
    assert_eq!(class_after(&repo, |repo| repo.append(CONCERN, "# a comment is a change too\n")), "C");
}

// What a structure profile holds

// behavior-alpha-14-structure: A structure profile with `managed`, `link_kinds` and `extension_points` at its top is read with no reading error
#[test]
fn the_top_level_keys_are_read() {
    clean_desk(&format!("managed = [\"desk\"]\nlink_kinds = [\"grpc\"]\nextension_points = [\"Desk.ISeeder\"]\n\n{PLAIN}"));
}

// behavior-alpha-14-structure: A `[builder]` table with a `command` is read with no reading error
#[test]
fn a_builder_with_a_command_is_read() {
    clean_desk(&format!("[builder]\ncommand = \"dotnet azimuth-graph-dotnet\"\n\n{PLAIN}"));
}

// behavior-alpha-14-structure: A key of `[builder]` that only the graph builder reads, such as `solution`, is no reading error of the core
#[test]
fn the_keys_of_the_graph_builder_are_left_to_it() {
    let builder = "[builder]\ncommand = \"dotnet azimuth-graph-dotnet\"\nsolution = \"Desk.sln\"\nworkspace = \"Cargo.toml\"\nroutes = \"axum\"\napp = \"app\"\nexclude = [\"**/*.d.ts\"]\nunheard_of = 1\n\n[[builder.convention]]\nfrom = \"layout\"\nto = \"page\"\nin = \"folder\"\n\n[builder.language_pages]\nfolder = \"app/[lang]\"\n\n[[builder.language_rewrite]]\nsegment = \"ru\"\npublic_prefix = \"/ru\"\n\n[[builder.metadata_route]]\nfile = \"app/sitemap.ts\"\nroute = \"/sitemap.xml\"\n\n[[builder.test_call]]\nfunction = \"test\"\nfrom = \"vitest\"\n";
    clean_desk(&format!("{builder}\n{PLAIN}"));
}

// behavior-alpha-14-structure: A `[[kind]]` with `name`, `role`, `match` and `unit_name` is read with no reading error
#[test]
fn kinds_of_every_role_with_every_key_are_read() {
    let mut profile = PLAIN.to_string();
    profile.push_str(&kind("shared", "shared", "side = \"server\"\n"));
    profile.push_str(&kind("private", "private", "follow = \"used properties\"\n"));
    profile.push_str(&kind("global", "global", "units = \"exports\"\n"));
    profile.push_str(&kind("setup", "setup", "discovered_through = [\"Desk.ISetup\", \"Desk.IModule\"]\n"));
    profile.push_str(&kind("test", "test", ""));
    profile.push_str(&kind("apparatus", "apparatus", "measuring = true\n"));
    profile.push_str(&kind("other", "other", "measuring = false\n"));
    profile.push_str(&kind("page", "operation", "discovered_through = \"Desk.IEndpoint\"\nserves = \"page\"\n"));
    clean_desk(&profile);
}

// behavior-alpha-14-structure: A `match` by a path pattern and a `match` by code are both read with no reading error
#[test]
fn a_match_by_path_and_a_match_by_code_are_read() {
    let mut profile = PLAIN.to_string();
    for (index, matched) in [
        "{ path = [\"desk/{Name}.cs\", \"desk/{Name}.fs\"] }",
        "{ implements = [\"Desk.IEndpoint\"] }",
        "{ nested_implements = [\"Desk.IEndpoint\"] }",
        "{ derives_from = [\"Desk.Entity\"] }",
        "{ method_attribute = \"Xunit.FactAttribute\" }",
        "{ dbset_of = [\"Desk.DeskDbContext\"] }",
        "{ any_type = true, path = \"desk/{Name}.cs\" }",
        "{ run_by_start_up = true }",
        "{ bound_as_options = true }",
        "{ under_suite_path = true }",
        "{ directive = \"use client\" }",
        "{ only_function_exports = true }",
        "{ no_jsx = true }",
    ]
    .iter()
    .enumerate()
    {
        profile.push_str(&format!("\n[[kind]]\nname = \"by-{index}\"\nrole = \"shared\"\nmatch = {matched}\nunit_name = \"{{type}}\"\n"));
    }
    clean_desk(&profile);
}

// behavior-alpha-14-structure: A `match` with `fn_attribute` is read with no reading error
#[test]
fn a_match_by_function_attribute_is_read() {
    clean_desk("[[kind]]\nname = \"desk-test\"\nrole = \"test\"\nmatch = { fn_attribute = [\"test\", \"tokio::test\"] }\nunit_name = \"{module}\"\n");
}

// behavior-alpha-14-structure: A `match` with `cfg_test` is read with no reading error
#[test]
fn a_match_by_cfg_test_is_read() {
    clean_desk("[[kind]]\nname = \"desk-test\"\nrole = \"test\"\nmatch = { cfg_test = true }\nunit_name = \"{module}\"\n");
}

// behavior-alpha-14-structure: A `[[kind]]` with `reached_with` is read with no reading error
#[test]
fn a_kind_with_reached_with_is_read() {
    clean_desk(&format!("{PLAIN}{}", kind("configuration", "shared", "reached_with = \"T\"\n")));
}

// Reading errors of a structure profile

// behavior-alpha-14-structure: A structure profile that is not TOML is a reading error
#[test]
fn a_structure_profile_that_is_not_toml_is_a_reading_error() {
    expect_fault(PLAIN, "this is = = not toml [\n", &[]);
}

// behavior-alpha-14-structure: An unknown key at the top of a structure profile is a reading error
#[test]
fn an_unknown_key_at_the_top_is_a_reading_error() {
    expect_fault(PLAIN, &format!("colour = \"blue\"\n{PLAIN}"), &["colour"]);
    expect_fault(PLAIN, &format!("{PLAIN}\n[shelf]\nname = \"north\"\n"), &["shelf"]);
}

// behavior-alpha-14-structure: An unknown key on a kind, such as `discoverd_through`, is a reading error
#[test]
fn an_unknown_key_on_a_kind_is_a_reading_error() {
    expect_fault(PLAIN, &format!("{PLAIN}discoverd_through = \"Desk.IEndpoint\"\n"), &["discoverd_through"]);
    let misspelt = PLAIN.replace("match = { ", "match = { paht = \"desk\", ");
    expect_fault(PLAIN, &misspelt, &["paht"]);
}

// behavior-alpha-14-structure: A `[builder]` table with no `command` is a reading error
#[test]
fn a_builder_with_no_command_is_a_reading_error() {
    let sound = format!("[builder]\ncommand = \"dotnet azimuth-graph-dotnet\"\n\n{PLAIN}");
    let faulty = format!("[builder]\nsolution = \"Desk.sln\"\n\n{PLAIN}");
    expect_fault(&sound, &faulty, &["command"]);
}

// behavior-alpha-14-structure: A `[[kind]]` with no `name`, `role`, `match` or `unit_name` is a reading error
#[test]
fn a_kind_with_a_required_key_missing_is_a_reading_error() {
    for key in ["name", "role", "match", "unit_name"] {
        let kept: String = PLAIN.lines().filter(|line| !line.starts_with(&format!("{key} ="))).map(|line| format!("{line}\n")).collect();
        assert_ne!(kept, PLAIN);
        expect_fault(PLAIN, &kept, &[key]);
    }
}

// behavior-alpha-14-structure: A key of a structure profile with a value of the wrong TOML type is a reading error
#[test]
fn a_value_of_the_wrong_type_is_a_reading_error() {
    let sound = format!(
        "managed = [\"desk\"]\nlink_kinds = [\"grpc\"]\nextension_points = [\"Desk.ISeeder\"]\n\n[builder]\ncommand = \"dotnet azimuth-graph-dotnet\"\n\n{PLAIN}side = \"server\"\n{}",
        kind("apparatus", "apparatus", "measuring = true\n")
    );
    for (key, from, to) in [
        ("managed", "managed = [\"desk\"]", "managed = \"desk\""),
        ("link_kinds", "link_kinds = [\"grpc\"]", "link_kinds = \"grpc\""),
        ("extension_points", "extension_points = [\"Desk.ISeeder\"]", "extension_points = 1"),
        ("command", "command = \"dotnet azimuth-graph-dotnet\"", "command = 3"),
        ("name", "name = \"desk\"", "name = 3"),
        ("role", "role = \"operation\"", "role = 1"),
        ("match", "match = { path = \"desk/{Name}.txt\" }", "match = \"desk\""),
        ("path", "path = \"desk/{Name}.txt\"", "path = 3"),
        ("unit_name", "unit_name = \"{Name}\"\nside", "unit_name = [\"{Name}\"]\nside"),
        ("side", "side = \"server\"", "side = 1"),
        ("measuring", "measuring = true", "measuring = \"yes\""),
    ] {
        assert_eq!(sound.matches(from).count(), 1, "{from}");
        expect_fault(&sound, &sound.replace(from, to), &[key]);
    }
    expect_fault(PLAIN, &format!("include = \"{CONCERN}\"\n{PLAIN}"), &["include"]);
}

// behavior-alpha-14-structure: A `role` that is not one of the eight roles is a reading error
#[test]
fn a_role_outside_the_eight_is_a_reading_error() {
    expect_fault(PLAIN, &PLAIN.replace("role = \"operation\"", "role = \"slice\""), &["slice"]);
}

// behavior-alpha-14-structure: `measuring = true` on a kind whose role is not apparatus is a reading error
#[test]
fn measuring_outside_apparatus_is_a_reading_error() {
    let sound = format!("{PLAIN}{}", kind("harness", "apparatus", "measuring = true\n"));
    for role in ["operation", "test", "shared"] {
        expect_fault(&sound, &sound.replace("role = \"apparatus\"", &format!("role = \"{role}\"")), &["measuring"]);
    }
}

// behavior-alpha-14-structure: `discovered_through` on a kind whose role is neither operation nor setup is a reading error
#[test]
fn discovered_through_outside_operation_and_setup_is_a_reading_error() {
    let sound = format!("{PLAIN}{}", kind("start", "setup", "discovered_through = \"Desk.ISetup\"\n"));
    for role in ["private", "shared", "global", "test", "apparatus", "other"] {
        expect_fault(&sound, &sound.replace("role = \"setup\"", &format!("role = \"{role}\"")), &["discovered_through"]);
    }
}

// behavior-alpha-14-structure: A `link_kinds` entry `route` is a reading error
#[test]
fn the_link_kind_route_is_reserved() {
    let sound = format!("link_kinds = [\"grpc\"]\n{PLAIN}");
    expect_fault(&sound, &sound.replace("\"grpc\"", "\"grpc\", \"route\""), &["route"]);
}

// behavior-alpha-14-structure: A `link_kinds` entry `message` is a reading error
#[test]
fn the_link_kind_message_is_reserved() {
    let sound = format!("link_kinds = [\"grpc\"]\n{PLAIN}");
    expect_fault(&sound, &sound.replace("\"grpc\"", "\"message\""), &["message"]);
}

// behavior-alpha-14-structure: On a reading error in a structure profile `azimuth lint` reports it and ends with status 2
#[test]
fn lint_reports_a_reading_error_of_a_structure_profile() {
    let repo = clean_desk(PLAIN);
    repo.write(PROFILE, &format!("colour = \"blue\"\n{PLAIN}"));
    let output = repo.azimuth(&["lint", "--json"]);
    output.expect_status(2);
    let document = output.json();
    assert_eq!(document["format"], "error-1", "{document:#}");
    assert_eq!(document["errors"][0]["file"], PROFILE, "{document:#}");
    let message = document["errors"][0]["message"].as_str().unwrap_or_default();
    assert!(message.contains("colour"), "{document:#}");
    let plain = repo.azimuth(&["lint"]);
    plain.expect_status(2);
    assert!(plain.text().contains(message), "{}", plain.text());
}

// behavior-alpha-14-structure: On a reading error in a structure profile `azimuth status` prints it and nothing else
#[test]
fn status_prints_a_reading_error_of_a_structure_profile_and_nothing_else() {
    let repo = clean_desk(PLAIN);
    repo.write(PROFILE, &format!("colour = \"blue\"\n{PLAIN}"));
    let before = repo.snapshot();

    let lint = repo.azimuth(&["lint", "--json"]);
    lint.expect_status(2);
    let status = repo.azimuth(&["status", "--json"]);
    status.expect_status(2);
    assert_eq!(status.json()["errors"], lint.json()["errors"]);
    for field in ["requirements", "checks", "suites", "findings"] {
        assert!(status.json().get(field).is_none(), "status answered despite the error: {}", status.stdout);
    }

    let plain = repo.azimuth(&["status"]);
    plain.expect_status(2);
    assert!(plain.text().contains("colour"), "{}", plain.text());
    assert!(!plain.text().contains(LOAN_LIMIT), "{}", plain.text());
    assert_eq!(repo.snapshot(), before);
}

// Sides

// behavior-alpha-14-structure: `azimuth lint` reports a side in a component's `sides` that no kind of the structure profile reading the component declares
#[test]
fn lint_names_a_component_side_that_no_kind_declares() {
    let repo = sided_component("\"browser\", \"server\"");
    let browser = kind("page", "operation", "side = \"browser\"\n");
    let server = kind("handler", "operation", "side = \"server\"\n");
    give_profile(&repo, &format!("{browser}{server}"), &[]);
    expect_clean(&repo);
    repo.write(PROFILE, &browser);
    expect_side_finding(&repo, "server");
    let findings = repo.lint_findings(1);
    assert_eq!(findings.len(), 1, "{findings:#?}");
}

// behavior-alpha-14-structure: A component whose `sides` are each declared by a kind of its structure profile gives no finding
#[test]
fn sides_that_the_kinds_declare_give_no_finding() {
    let repo = sided_component("\"browser\", \"server\"");
    let profile = format!("{}{}", kind("page", "operation", "side = \"browser\"\n"), kind("handler", "operation", "side = \"server\"\n"));
    give_profile(&repo, &profile, &[]);
    expect_clean(&repo);
}

// Concern files

// behavior-alpha-14-structure: A structure profile whose `include` names concern files is read with them as one structure profile of the area
#[test]
fn the_concern_files_are_read_as_part_of_the_profile() {
    let repo = sided_component("\"browser\", \"server\"");
    let browser = kind("page", "operation", "side = \"browser\"\n");
    let server = kind("handler", "operation", "side = \"server\"\n");
    give_profile(
        &repo,
        &format!("{}{PLAIN}", include(&[CONCERN, SECOND_CONCERN])),
        &[(CONCERN, browser.as_str()), (SECOND_CONCERN, server.as_str())],
    );
    expect_clean(&repo);
    repo.write(PROFILE, &format!("{}{PLAIN}", include(&[CONCERN])));
    expect_side_finding(&repo, "server");
}

// behavior-alpha-14-structure: A concern file with kinds, facts, finders, `[[reads]]` entries and rules is read with no reading error
#[test]
fn a_concern_file_with_every_table_of_a_concern_is_read() {
    let concern = format!(
        "extension_points = [\"Desk.ISeeder\"]\nlink_kinds = [\"grpc\"]\n{}\n[[fact]]\nname = \"low_level_http\"\nselect = [{{ creation = {{ type = [\"System.Net.Sockets.Socket\"] }} }}]\ncolumns = {{ api = \"callee\" }}\n\n[[need]]\nname = \"tests-call-desk\"\nreceiver = \"System.Net.Http.HttpClient\"\ncomponent = \"desk\"\n\n[[resource]]\nkind = \"setting\"\nedge = \"uses\"\nfiles = \"desk/*.json\"\nkeys = \"json\"\n\n[[reads]]\nfiles = \"desk/*.txt\"\nby = \"desk\"\n{}",
        kind("slice", "operation", ""),
        rule("slices-stand-alone", "level = \"warn\"\n")
    );
    let repo = desk_with_files(&format!("{}{PLAIN}", include(&[CONCERN])), &[(CONCERN, concern.as_str())]);
    let output = repo.azimuth(&["status", "--json"]);
    output.expect_status(0);
}

// behavior-alpha-14-structure: A path under `include` is read from the root of the repository
#[test]
fn an_included_path_starts_at_the_root_of_the_repository() {
    let repo = sided_component("\"browser\"");
    let browser = kind("page", "operation", "side = \"browser\"\n");
    give_profile(
        &repo,
        &format!("{}{PLAIN}", include(&["shared/slices.toml"])),
        &[("shared/slices.toml", browser.as_str()), ("azimuth/structure/shared/slices.toml", "this is = = not toml [\n")],
    );
    expect_clean(&repo);
}

// behavior-alpha-14-structure: A component side that only a kind of a concern file declares gives no finding
#[test]
fn a_side_that_a_concern_file_declares_is_published() {
    let repo = sided_component("\"browser\"");
    let browser = kind("page", "operation", "side = \"browser\"\n");
    give_profile(&repo, &format!("{}{PLAIN}", include(&[CONCERN])), &[(CONCERN, browser.as_str())]);
    expect_clean(&repo);
}

// behavior-alpha-14-structure: The further link kinds of a structure profile are those of its own `link_kinds` and of its concern files
#[test]
fn the_link_kinds_of_the_profile_and_of_its_concern_files_are_read() {
    let profile = format!("{}link_kinds = [\"grpc\"]\n{PLAIN}", include(&[CONCERN]));
    let repo = desk_with_files(&profile, &[(CONCERN, "link_kinds = [\"graphql\"]\n")]);
    expect_clean(&repo);
    repo.write(CONCERN, "link_kinds = [\"route\"]\n");
    repo.expect_reading_error_naming(CONCERN, &["route"]);
    repo.write(CONCERN, "link_kinds = [\"graphql\"]\n");
    repo.write(PROFILE, &profile.replace("\"grpc\"", "\"message\""));
    repo.expect_reading_error_naming(PROFILE, &["message"]);
}

// behavior-alpha-14-structure: An `include` path that names no file is a reading error
#[test]
fn an_included_path_that_names_no_file_is_a_reading_error() {
    let repo = clean_desk(PLAIN);
    repo.write(PROFILE, &format!("{}{PLAIN}", include(&["azimuth/structure/missing.toml"])));
    repo.expect_reading_error_naming(PROFILE, &["missing.toml"]);
}

// behavior-alpha-14-structure: A kind name in two files of one structure profile is a reading error
#[test]
fn a_kind_name_in_two_files_is_a_reading_error() {
    let slice = kind("slice", "operation", "");
    let includes = include(&[CONCERN, SECOND_CONCERN]);
    for (in_profile, first, second, files) in [
        (slice.as_str(), slice.as_str(), "", [PROFILE, CONCERN]),
        (PLAIN, slice.as_str(), slice.as_str(), [CONCERN, SECOND_CONCERN]),
    ] {
        let repo = desk_with_files(&format!("{includes}{in_profile}"), &[(CONCERN, ""), (SECOND_CONCERN, "")]);
        expect_clean(&repo);
        repo.write(CONCERN, first);
        repo.write(SECOND_CONCERN, second);
        expect_error_in_one_of(&repo, files, "slice");
    }
}

// behavior-alpha-14-structure: A kind name that stands twice in one file is a reading error
#[test]
fn a_kind_name_twice_in_one_file_is_a_reading_error() {
    let slice = kind("slice", "operation", "");
    let twice = format!("{slice}{slice}");
    expect_fault(&slice, &twice, &["slice"]);
    expect_concern_fault(&twice, &["slice"]);
}

// behavior-alpha-14-structure: A rule id in two files of one structure profile is a reading error
#[test]
fn a_rule_id_in_two_files_is_a_reading_error() {
    let own = rule("slices-stand-alone", "level = \"warn\"\n");
    let profile = format!("{}{PLAIN}{own}", include(&[CONCERN]));
    let other = rule("slices-stay-small", "level = \"warn\"\n");
    let repo = desk_with_files(&profile, &[(CONCERN, other.as_str())]);
    expect_clean(&repo);
    repo.write(CONCERN, &own);
    expect_error_in_one_of(&repo, [PROFILE, CONCERN], "slices-stand-alone");
}

// behavior-alpha-14-structure: `managed` in a concern file is a reading error
#[test]
fn managed_in_a_concern_file_is_a_reading_error() {
    expect_concern_fault("managed = [\"desk\"]\n", &["managed"]);
}

// behavior-alpha-14-structure: A `[builder]` table in a concern file is a reading error
#[test]
fn a_builder_in_a_concern_file_is_a_reading_error() {
    expect_concern_fault("[builder]\ncommand = \"dotnet azimuth-graph-dotnet\"\n", &["builder"]);
}

// behavior-alpha-14-structure: `include` in a concern file is a reading error
#[test]
fn include_in_a_concern_file_is_a_reading_error() {
    expect_concern_fault(&include(&[CONCERN]), &["include"]);
    expect_concern_fault("include = []\n", &["include"]);
}

// behavior-alpha-14-structure: An unknown key in a concern file is a reading error
#[test]
fn an_unknown_key_in_a_concern_file_is_a_reading_error() {
    expect_concern_fault("colour = \"blue\"\n", &["colour"]);
    expect_concern_fault(&kind("slice", "operation", "discoverd_through = \"Desk.IEndpoint\"\n"), &["discoverd_through"]);
}
