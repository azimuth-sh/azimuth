//! A workspace of the invented payouts product: one folder that holds a checkout of each of its
//! repositories side by side, as a developer's machine or a CI job does.
//!
//! - `payouts` is the model repository. It holds the project file, the model, the area `api` and
//!   its suite `api-checks`.
//! - `payouts-cli` is a code repository. It holds the area `cli` and its suite `cli-checks`, and
//!   its `.azimuth/checkouts.toml` names `payouts = "../payouts"`.
//! - `payouts-deploy` joins on request, with the area `deployment` and a suite `deploy-checks`.
//!
//! Every suite runs under the text adapter of Azimuth's test code, and every repository has one
//! commit on `main`. Nothing here depends on any other project's names.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use crate::{cli_version, Repo, PROJECT_FILE, REPOSITORY_FILE};

pub const MODEL_REPOSITORY: &str = "payouts";
pub const CODE_REPOSITORY: &str = "payouts-cli";
pub const DEPLOY_REPOSITORY: &str = "payouts-deploy";

/// The Checks of the payouts model: one in each repository's suite.
pub const API_LISTS_PAYOUTS: &str = "api-lists-payouts";
pub const CLI_SHOWS_A_PAYOUT: &str = "cli-shows-a-payout";
pub const DEPLOY_DECLARES_SERVICE: &str = "deployment-declares-the-service";

pub const CHECKOUTS_FILE: &str = ".azimuth/checkouts.toml";
pub const PAYOUTS_MODEL_SPEC: &str = "azimuth/capabilities/payouts/intent.md";
pub const PAYOUTS_MODEL_VERIFICATION: &str = "azimuth/capabilities/payouts/verification.md";

/// A folder that holds the checkouts of one project.
pub struct Workspace {
    pub model: Repo,
    pub cli: Repo,
}

impl Workspace {
    /// The model repository and one code repository, both on `main`, the code repository naming
    /// the model checkout in its `.azimuth/checkouts.toml`.
    pub fn new() -> Workspace {
        let model = Repo::in_new_folder(MODEL_REPOSITORY, "main");
        model.write("azimuth/project.toml", &project_file(&[MODEL_REPOSITORY, CODE_REPOSITORY]));
        model.write("azimuth/repository.toml", &repository_file(MODEL_REPOSITORY, MODEL_REPOSITORY, &[("api", &["."])]));
        model.write(PAYOUTS_MODEL_SPEC, &specification(&[("payouts-are-listed", "api-lists-payouts"), ("payouts-are-shown", "cli-shows-a-payout")]));
        model.write(PAYOUTS_MODEL_VERIFICATION, &verification(&[("payouts-are-listed", API_LISTS_PAYOUTS, "api-checks"), ("payouts-are-shown", CLI_SHOWS_A_PAYOUT, "cli-checks")]));
        model.write("suites/api-checks/list.test", &text_test(API_LISTS_PAYOUTS));
        model.write("api/payouts.txt", "the payouts the api lists\n");
        model.commit_all("the model of payouts");

        let cli = model.neighbor(CODE_REPOSITORY);
        cli.write("azimuth/repository.toml", &repository_file(MODEL_REPOSITORY, CODE_REPOSITORY, &[("cli", &["."])]));
        cli.write("suites/cli-checks/show.test", &text_test(CLI_SHOWS_A_PAYOUT));
        cli.write("cli/main.txt", "the command that shows a payout\n");
        cli.write(CHECKOUTS_FILE, &format!("{MODEL_REPOSITORY} = \"../{MODEL_REPOSITORY}\"\n"));
        cli.commit_all("the cli of payouts");
        Workspace { model, cli }
    }

    /// A third repository that holds the area `deployment` and a suite of one Check, declared in
    /// the project file and in the model. Its `.azimuth/checkouts.toml` names the model checkout.
    /// The model repository is committed again with the declarations.
    pub fn add_deploy(&self) -> Repo {
        let deploy = self.model.neighbor(DEPLOY_REPOSITORY);
        deploy.write("azimuth/repository.toml", &repository_file(MODEL_REPOSITORY, DEPLOY_REPOSITORY, &[("deployment", &["."])]));
        deploy.write("suites/deploy-checks/service.test", &text_test(DEPLOY_DECLARES_SERVICE));
        deploy.write("deploy/service.txt", "the service the deployment declares\n");
        deploy.write(CHECKOUTS_FILE, &format!("{MODEL_REPOSITORY} = \"../{MODEL_REPOSITORY}\"\n"));
        deploy.commit_all("the deployment of payouts");

        self.model.replace(
            "azimuth/project.toml",
            &format!("[[repository]]\nname = \"{CODE_REPOSITORY}\"\ntarget = \"main\"\n"),
            &format!(
                "[[repository]]\nname = \"{CODE_REPOSITORY}\"\ntarget = \"main\"\n\n[[repository]]\nname = \"{DEPLOY_REPOSITORY}\"\ntarget = \"main\"\n"
            ),
        );
        self.model.replace(
            "azimuth/project.toml",
            &format!("[[area]]\nname = \"cli\"\nrepository = \"{CODE_REPOSITORY}\"\n"),
            &format!(
                "[[area]]\nname = \"cli\"\nrepository = \"{CODE_REPOSITORY}\"\n\n[[area]]\nname = \"deployment\"\nrepository = \"{DEPLOY_REPOSITORY}\"\n"
            ),
        );
        self.model.append(
            "azimuth/project.toml",
            &format!("\n{}", suite_table("deploy-checks", "deployment")),
        );
        self.model.append(
            PAYOUTS_MODEL_SPEC,
            "\n### Requirement: deployment-runs-the-service\nThe deployment declares the service of payouts.\nReason: a service that is not declared is not run.\n\n#### Scenario: deployment-declares-the-service\nThe deployment names the service.\n",
        );
        self.model.append(
            PAYOUTS_MODEL_VERIFICATION,
            &format!("\n### Requirement: deployment-runs-the-service\n#### Scenario: deployment-declares-the-service\n- Check: {DEPLOY_DECLARES_SERVICE}\n  Suite: deploy-checks\n  The deployment names the service.\n"),
        );
        self.model.commit_all("the deployment joins the project");
        deploy
    }

    /// The workspace as it stands before the code repository joins the project: `payouts-cli` holds
    /// a Cargo package at `cargo/`, no `azimuth/repository.toml` and no `.azimuth/checkouts.toml`,
    /// and runs on a machine with no .NET and no npm, so that only the Cargo suite can be found.
    pub fn before_joining() -> Workspace {
        let mut workspace = Workspace::new();
        let cli = &mut workspace.cli;
        cli.remove(REPOSITORY_FILE);
        cli.remove(CHECKOUTS_FILE);
        cli.remove("suites");
        crate::copy_tree(&crate::sample_source().join("cargo"), &cli.path("cargo"));
        cli.commit_all("the cli before it joins");
        let path = cli.path_without_programs(&["dotnet", "npx"]);
        cli.set_env("PATH", &path);
        workspace
    }

    /// Declares one more area of `payouts-cli` in the project file of the model.
    pub fn declare_cli_area(&self, area: &str) {
        self.model.append(
            PROJECT_FILE,
            &format!("\n[[area]]\nname = \"{area}\"\nrepository = \"{CODE_REPOSITORY}\"\n"),
        );
    }

    /// Writes the `repository.toml` of `payouts-cli` with these areas and mounts.
    pub fn mount_in_cli(&self, areas: &[(&str, &[&str])]) {
        self.cli.write(REPOSITORY_FILE, &repository_file(MODEL_REPOSITORY, CODE_REPOSITORY, areas));
    }

    /// Writes the `repository.toml` of `payouts` with these areas and mounts.
    pub fn mount_in_model(&self, areas: &[(&str, &[&str])]) {
        self.model.write(REPOSITORY_FILE, &repository_file(MODEL_REPOSITORY, MODEL_REPOSITORY, areas));
    }

    /// The folder of a checkout in the workspace, as a person would write it in a path.
    pub fn folder(&self, name: &str) -> PathBuf {
        self.model.beside(name)
    }
}

impl Default for Workspace {
    fn default() -> Self {
        Self::new()
    }
}

impl Repo {
    /// A repository of its own in a new temporary folder with a home folder and a git
    /// configuration, on `branch`, holding only `.azimuth/.gitignore`. The caller writes the files
    /// and commits.
    pub fn in_new_folder(name: &str, branch: &str) -> Repo {
        let temp = tempfile::Builder::new().prefix("azimuth-workspace-").tempdir().expect("a temporary folder");
        fs::create_dir_all(temp.path().join("home")).unwrap();
        fs::write(
            temp.path().join("gitconfig"),
            "[user]\n\tname = Sample Author\n\temail = author@payouts.invalid\n[init]\n\tdefaultBranch = main\n[advice]\n\tdetachedHead = false\n[protocol \"file\"]\n\tallow = always\n",
        )
        .unwrap();
        let root = temp.path().join(name);
        fs::create_dir_all(&root).unwrap();
        let repo = Repo { root, temp: Arc::new(temp), extra_env: Vec::new() };
        repo.git(&["init", "--quiet", "-b", branch]);
        repo.write(".azimuth/.gitignore", "*\n");
        repo
    }

    /// Another repository in the same temporary folder, on `main`, holding only `.azimuth/.gitignore`.
    pub fn neighbor(&self, name: &str) -> Repo {
        let root = self.temp.path().join(name);
        fs::create_dir_all(&root).unwrap();
        let repo = Repo { root, temp: Arc::clone(&self.temp), extra_env: self.extra_env.clone() };
        repo.git(&["init", "--quiet", "-b", "main"]);
        repo.write(".azimuth/.gitignore", "*\n");
        repo
    }

    /// A git worktree of this repository in a folder of the workspace, on a new branch.
    pub fn worktree_beside(&self, name: &str, branch: &str) -> Repo {
        let root = self.temp.path().join(name);
        self.git(&["worktree", "add", "--quiet", "-b", branch, root.to_str().unwrap()]);
        let repo = Repo { root, temp: Arc::clone(&self.temp), extra_env: self.extra_env.clone() };
        repo.write(".azimuth/.gitignore", "*\n");
        repo
    }
}

/// The project file of the payouts model for the given repositories. Each repository but the model
/// repository gets an area of its own, `cli` for `payouts-cli` and `deployment` for
/// `payouts-deploy`.
pub fn project_file(repositories: &[&str]) -> String {
    let mut text = format!("cli = \"{}\"\n", cli_version());
    for name in repositories {
        text.push_str(&format!("\n[[repository]]\nname = \"{name}\"\ntarget = \"main\"\n"));
    }
    for name in repositories {
        let area = area_of(name);
        text.push_str(&format!("\n[[area]]\nname = \"{area}\"\nrepository = \"{name}\"\n"));
    }
    for name in repositories {
        text.push('\n');
        text.push_str(&suite_table(&format!("{}-checks", area_of(name)), area_of(name)));
    }
    text
}

fn area_of(repository: &str) -> &'static str {
    match repository {
        MODEL_REPOSITORY => "api",
        CODE_REPOSITORY => "cli",
        DEPLOY_REPOSITORY => "deployment",
        other => panic!("no area of {other} in the payouts workspace"),
    }
}

/// A suite of the text adapter in `suites/<name>/`, a path from the root of its area's repository.
pub fn suite_table(name: &str, area: &str) -> String {
    format!(
        "[[suite]]\nname = \"{name}\"\narea = \"{area}\"\npath = \"suites/{name}\"\nadapter = \"text-suite-adapter\"\nmarker = \"# Check: <id>\"\nneeds = []\n"
    )
}

/// The `azimuth/repository.toml` of a repository: the model repository, its own name, and its
/// areas with their mounts.
pub fn repository_file(model_repository: &str, name: &str, areas: &[(&str, &[&str])]) -> String {
    let mut text = format!("model_repository = \"{model_repository}\"\nname = \"{name}\"\n");
    for (area, mounts) in areas {
        let mounts: Vec<String> = mounts.iter().map(|mount| format!("\"{mount}\"")).collect();
        text.push_str(&format!("\n[[area]]\nname = \"{area}\"\nmounts = [{}]\n", mounts.join(", ")));
    }
    text
}

/// An `intent.md` of Requirements, each with one Scenario.
pub fn specification(pairs: &[(&str, &str)]) -> String {
    let mut text = String::from("# Payouts\n");
    for (requirement, scenario) in pairs {
        text.push_str(&format!("\n### Requirement: {requirement}\nThe product keeps this promise.\nReason: a person relies on this promise.\n\n#### Scenario: {scenario}\nThe promise holds in one case.\n"));
    }
    text
}

/// A `verification.md` with one Check under the Scenario of the same name as the Check, each
/// with the suite it names.
pub fn verification(triples: &[(&str, &str, &str)]) -> String {
    let mut text = String::new();
    for (requirement, check, suite) in triples {
        text.push_str(&format!("### Requirement: {requirement}\n#### Scenario: {check}\n- Check: {check}\n  Suite: {suite}\n  The promise holds in one case.\n\n"));
    }
    text
}

/// A text test of the apparatus that passes and carries the marker of one Check.
pub fn text_test(check: &str) -> String {
    format!("# Check: {check}\noutcome: passed\n")
}

impl Repo {
    /// Runs `azimuth status --json`, which must stop on a reading error with status 2, and returns
    /// the entries of `error-1`, each with `kind`, `file` and `message`.
    pub fn reading_errors(&self) -> Vec<serde_json::Value> {
        let output = self.azimuth(&["status", "--json"]);
        output.expect_status(2);
        let document = output.json();
        assert_eq!(document["format"], "error-1", "{document:#}");
        let errors = document["errors"].as_array().cloned().unwrap_or_default();
        assert!(!errors.is_empty(), "error-1 lists no error: {document:#}");
        for error in &errors {
            crate::entry_has_kind_file_line_message(error);
        }
        errors
    }

    /// The messages of the reading errors, one per line.
    pub fn reading_error_messages(&self) -> String {
        self.reading_errors()
            .iter()
            .map(|error| error["message"].as_str().unwrap_or_default().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Asserts that the reading errors name `file` and that one message holds every word.
    pub fn expect_reading_error_naming(&self, file: &str, words: &[&str]) {
        let errors = self.reading_errors();
        let named: Vec<_> = errors.iter().filter(|error| error["file"] == file).collect();
        assert!(!named.is_empty(), "no error names {file}: {errors:#?}");
        assert!(
            named.iter().any(|error| {
                let message = error["message"].as_str().unwrap_or_default();
                words.iter().all(|word| message.contains(word))
            }),
            "no error of {file} holds {words:?}: {errors:#?}"
        );
    }
}

/// The one line of a printed text that holds `name` as a word of its own, such as `payouts` in
/// "payouts: ../payouts, branch main" and not in "payouts-cli". Fails when no line or several do.
pub fn line_of_repository(text: &str, name: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| {
            line.split_whitespace().any(|word| word.trim_matches(|c: char| ",;:()\"'`".contains(c)) == name)
        })
        .collect();
    assert_eq!(lines.len(), 1, "{} lines name the repository {name}:\n{text}", lines.len());
    lines[0].to_string()
}

/// The entry of `repositories` in a document that holds `name` as one of its strings.
pub fn repository_entry(document: &serde_json::Value, name: &str) -> serde_json::Value {
    let entries = document["repositories"].as_array().unwrap_or_else(|| panic!("no `repositories` list:\n{document:#}"));
    let found: Vec<&serde_json::Value> =
        entries.iter().filter(|entry| crate::all_strings(entry).iter().any(|text| text == name)).collect();
    assert_eq!(found.len(), 1, "{} entries name {name}:\n{document:#}", found.len());
    found[0].clone()
}

/// Whether a JSON value holds `true` anywhere.
pub fn holds_true(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Bool(flag) => *flag,
        serde_json::Value::Array(items) => items.iter().any(holds_true),
        serde_json::Value::Object(map) => map.values().any(holds_true),
        _ => false,
    }
}

impl Workspace {
    /// Lets the model repository name the code repository's checkout, so that `--all` and status
    /// in `payouts` see it.
    pub fn model_names_cli(&self) {
        self.model.write(CHECKOUTS_FILE, &format!("{CODE_REPOSITORY} = \"../{CODE_REPOSITORY}\"\n"));
    }

    /// `payouts-cli` mounts only these folders, so a file elsewhere is in no area.
    pub fn cli_mounts_only_its_folders(&self) {
        self.mount_in_cli(&[("cli", &["cli", "suites", "azimuth"])]);
    }

    /// `payouts` mounts only these folders, so a file elsewhere is in no area.
    pub fn model_mounts_only_its_folders(&self) {
        self.mount_in_model(&[("api", &["api", "suites", "azimuth"])]);
    }
}

/// Findings of a lint document whose `file` is the path, with or without a closing slash.
pub fn findings_of_path<'a>(findings: &'a [serde_json::Value], path: &str) -> Vec<&'a serde_json::Value> {
    findings
        .iter()
        .filter(|finding| finding["file"].as_str().is_some_and(|file| file.trim_end_matches('/') == path.trim_end_matches('/')))
        .collect()
}

impl Workspace {
    /// The project of three repositories as `payouts-cli` sees it: it names the model and the
    /// deployment, and the deployment names another checkout of the model, in the folder `main`,
    /// as a model checkout that is older than the one beside it and pins another CLI version.
    /// Returns the deployment and that other model checkout.
    pub fn deploy_with_another_model(&self) -> (Repo, Repo) {
        let deploy = self.add_deploy();
        self.cli.append(CHECKOUTS_FILE, &format!("{DEPLOY_REPOSITORY} = \"../{DEPLOY_REPOSITORY}\"\n"));
        let other_root = self.model.beside("main").join(MODEL_REPOSITORY);
        std::fs::create_dir_all(other_root.parent().unwrap()).unwrap();
        self.model.git(&["clone", "--quiet", self.model.root().to_str().unwrap(), other_root.to_str().unwrap()]);
        let other = Repo { root: other_root, temp: Arc::clone(&self.model.temp), extra_env: self.model.extra_env.clone() };
        other.git(&["reset", "--quiet", "--hard", "HEAD~1"]);
        other.replace(PROJECT_FILE, &format!("cli = \"{}\"", cli_version()), &format!("cli = \"{}\"", crate::OTHER_CLI));
        other.write(".azimuth/.gitignore", "*\n");
        deploy.write(CHECKOUTS_FILE, &format!("{MODEL_REPOSITORY} = \"../main/{MODEL_REPOSITORY}\"\n"));
        (deploy, other)
    }
}
