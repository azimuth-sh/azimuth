//! Section "The install script in a code repository" of docs/increments/several-repositories.md.
//! The stand-in releases, the stand-in `uname` and the cleared environment are those of
//! `install_script.rs`; the working folder is the code repository `payouts-cli`, and the model
//! checkout `payouts` stands beside it.
//!
//! The script is `site/install`. A test runs its text through `sh`, as the install line pipes it,
//! with a home folder of its own and with `AZIMUTH_RELEASES` pointing at a local folder that
//! stands in for the releases. The stand-in mirrors the layout of GitHub's release addresses:
//!
//! - `<base>/latest/download/VERSION`, the "latest release" address;
//! - `<base>/download/v<version>/azimuth-<version>-<target>`, `.../SHA256SUMS` and `.../VERSION`.
//!
//! A stand-in binary is a small shell script that prints its version for `--version`. A
//! stand-in `uname` comes first on `PATH`, so both targets and an unsupported one can be tested
//! on any machine. The environment is cleared, so nothing of the machine's own setup reaches the
//! script.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use azimuth_tests::*;
use tempfile::TempDir;

const FIRST: &str = "0.2.0-alpha.7";
const SECOND: &str = "0.2.0-alpha.8";
const NO_RELEASE: &str = "0.2.0-alpha.99";
const MAC: (&str, &str) = ("Darwin", "arm64");
const LINUX: (&str, &str) = ("Linux", "x86_64");
const MAC_TARGET: &str = "aarch64-apple-darwin";
const LINUX_TARGET: &str = "x86_64-unknown-linux-musl";

fn script() -> PathBuf {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/install");
    assert!(path.is_file(), "the install script is not at {} yet", path.display());
    path
}

/// The bytes of a stand-in binary. Each version and target has bytes of its own, so a test can
/// tell which file was installed.
fn binary(version: &str, target: &str) -> String {
    format!("#!/bin/sh\n# stand-in azimuth for {target}\nif [ \"$1\" = \"--version\" ]; then echo {version}; fi\n")
}

/// The bytes of a stand-in adapter, with a file of its own for each version and target.
fn adapter(version: &str, target: &str) -> String {
    format!("#!/bin/sh\n# stand-in azimuth-cargo for {target}\nif [ \"$1\" = \"--version\" ]; then echo {version}; fi\n")
}

/// Everything one test needs, inside one temporary folder. Only `home` may change when the
/// script runs; `work` is where it is started.
struct Machine {
    _temp: TempDir,
    root: PathBuf,
    home: PathBuf,
    work: PathBuf,
    releases: PathBuf,
    tools: PathBuf,
    scratch: PathBuf,
    /// Files outside the home that a test lets the script or a stand-in write.
    allowed: Vec<PathBuf>,
}

impl Machine {
    fn new() -> Machine {
        let temp = tempfile::tempdir().unwrap();
        // The canonical path, so that a link the script writes compares equal on macOS, where the
        // temporary folder sits behind `/var` -> `/private/var`.
        let root = fs::canonicalize(temp.path()).unwrap();
        let machine = Machine {
            home: root.join("home"),
            work: root.join("payouts-cli"),
            releases: root.join("releases"),
            tools: root.join("tools"),
            scratch: root.join("scratch"),
            allowed: Vec::new(),
            root,
            _temp: temp,
        };
        for dir in [&machine.home, &machine.work, &machine.releases, &machine.tools, &machine.scratch] {
            fs::create_dir_all(dir).unwrap();
        }
        machine.set_system(MAC);
        machine
    }

    fn git_repository(&self) {
        let status = Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(&self.work)
            .env("HOME", &self.home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .status()
            .unwrap();
        assert!(status.success());
    }

    fn pin(&self, version: &str) {
        fs::create_dir_all(self.work.join("azimuth")).unwrap();
        fs::write(
            self.work.join("azimuth/project.toml"),
            format!("cli = \"{version}\"\n\n[[repository]]\nname = \"library-desk\"\ntarget = \"main\"\n"),
        )
        .unwrap();
        fs::write(self.work.join("azimuth/repository.toml"), "model_repository = \"library-desk\"\nname = \"library-desk\"\n").unwrap();
    }

    /// The stand-in `uname`: `-s` gives the system and `-m` or `-p` the processor.
    fn set_system(&self, (system, processor): (&str, &str)) {
        let path = self.tools.join("uname");
        fs::write(
            &path,
            format!(
                "#!/bin/sh\ncase \"$*\" in\n  -m|-p) echo {processor} ;;\n  -sm) echo {system} {processor} ;;\n  -ms) echo {system} {processor} ;;\n  -a) echo {system} host 1.0 {processor} ;;\n  *) echo {system} ;;\nesac\n"
            ),
        )
        .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn release_dir(&self, version: &str) -> PathBuf {
        self.releases.join("download").join(format!("v{version}"))
    }

    /// Publishes a release with both targets, its sums file and its `VERSION`.
    fn publish(&self, version: &str) {
        let dir = self.release_dir(version);
        fs::create_dir_all(&dir).unwrap();
        let mut sums = String::new();
        for target in [MAC_TARGET, LINUX_TARGET] {
            let name = format!("azimuth-{version}-{target}");
            let bytes = binary(version, target);
            fs::write(dir.join(&name), &bytes).unwrap();
            sums.push_str(&format!("{}  {name}\n", sha256_hex(bytes.as_bytes())));
            let name = format!("azimuth-cargo-{version}-{target}");
            let bytes = adapter(version, target);
            fs::write(dir.join(&name), &bytes).unwrap();
            sums.push_str(&format!("{}  {name}\n", sha256_hex(bytes.as_bytes())));
            let name = format!("azimuth-graph-rust-{version}-{target}");
            let bytes = format!("#!/bin/sh\n# stand-in azimuth-graph-rust for {target}\nif [ \"$1\" = \"--version\" ]; then echo {version}; fi\n");
            fs::write(dir.join(&name), &bytes).unwrap();
            sums.push_str(&format!("{}  {name}\n", sha256_hex(bytes.as_bytes())));
        }
        fs::write(dir.join("SHA256SUMS"), sums).unwrap();
        fs::write(dir.join("VERSION"), format!("{version}\n")).unwrap();
    }

    fn set_latest(&self, version: &str) {
        let dir = self.releases.join("latest/download");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("VERSION"), format!("{version}\n")).unwrap();
    }

    /// Writes into a release's sums file a sum that matches no file of that release.
    fn break_sum(&self, version: &str, target: &str) {
        let path = self.release_dir(version).join("SHA256SUMS");
        let name = format!("azimuth-{version}-{target}");
        let text = fs::read_to_string(&path).unwrap();
        let broken: String = text
            .lines()
            .map(|line| if line.ends_with(&name) { format!("{}  {name}\n", sha256_hex(b"another file")) } else { format!("{line}\n") })
            .collect();
        fs::write(path, broken).unwrap();
    }

    /// Writes into a release's sums file a sum that matches no file of that release, for the adapter.
    fn break_adapter_sum(&self, version: &str, target: &str) {
        let path = self.release_dir(version).join("SHA256SUMS");
        let name = format!("azimuth-cargo-{version}-{target}");
        let text = fs::read_to_string(&path).unwrap();
        let broken: String = text
            .lines()
            .map(|line| if line.ends_with(&name) { format!("{}  {name}\n", sha256_hex(b"another file")) } else { format!("{line}\n") })
            .collect();
        fs::write(path, broken).unwrap();
    }

    /// Takes a file out of a release, as an address that answers "not found".
    fn remove_from_release(&self, version: &str, name: &str) {
        fs::remove_file(self.release_dir(version).join(name)).unwrap();
    }

    fn installed_adapter(&self, version: &str) -> PathBuf {
        self.home.join(".azimuth/versions").join(version).join("azimuth-cargo")
    }

    fn address(&self) -> String {
        format!("file://{}", self.releases.display())
    }

    fn installed(&self, version: &str) -> PathBuf {
        self.home.join(".azimuth/versions").join(version).join("azimuth")
    }

    fn link(&self) -> PathBuf {
        self.home.join(".azimuth/bin/azimuth")
    }

    /// The file the link points at, resolved, or `None` when there is no link.
    fn link_target(&self) -> Option<PathBuf> {
        let link = self.link();
        let meta = fs::symlink_metadata(&link).ok()?;
        assert!(meta.file_type().is_symlink(), "{} is not a link", link.display());
        Some(fs::canonicalize(&link).unwrap_or_else(|e| panic!("the link points at nothing: {e}")))
    }

    /// Runs the script in the working folder, or in a folder below it.
    fn install_in(&self, below_work: &str) -> Output {
        self.run(below_work, &fs::read_to_string(script()).unwrap(), &[], true)
    }

    /// Runs a text through `sh` in a folder below the working folder, with extra variables, and
    /// with `AZIMUTH_RELEASES` only when `stand_in` is true.
    fn run(&self, below_work: &str, text: &str, extra: &[(&str, &str)], stand_in: bool) -> Output {
        let dir = self.work.join(below_work);
        fs::create_dir_all(&dir).unwrap();
        let outside_home = self.snapshot_outside_home();
        let real_azimuth = real_home_azimuth();
        let mut command = Command::new("sh");
        command
            .current_dir(&dir)
            .env_clear()
            .env("PATH", format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", self.tools.display()))
            .env("HOME", &self.home)
            .env("TMPDIR", &self.scratch)
            .env("GIT_CONFIG_NOSYSTEM", "1");
        if stand_in {
            command.env("AZIMUTH_RELEASES", self.address());
        }
        for (name, value) in extra {
            command.env(name, value);
        }
        // A closed port for every proxy, so a script that reaches past the stand-in fails.
        for proxy in ["http_proxy", "https_proxy", "HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "all_proxy"] {
            command.env(proxy, "http://127.0.0.1:9");
        }
        // The text goes to `sh` on standard input, as `curl ... | sh` hands it over.
        let output = run_with_time_limit(command, Duration::from_secs(60), Some(text));
        assert_eq!(self.snapshot_outside_home(), outside_home, "the script wrote outside the test's home:\n{}", output.text());
        assert!(
            fs::read_dir(&self.scratch).unwrap().next().is_none(),
            "the script left files in its temporary folder:\n{}",
            output.text()
        );
        assert_eq!(real_home_azimuth(), real_azimuth, "the script touched the real ~/.azimuth");
        output
    }

    fn install(&self) -> Output {
        self.install_in("")
    }

    fn snapshot_outside_home(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut entries = BTreeMap::new();
        snapshot(&self.root, &self.root, &self.home, &mut entries);
        entries.retain(|path, _| !self.allowed.iter().any(|allowed| self.root.join(path) == *allowed));
        entries
    }

    /// Every path under `~/.azimuth`, with its content, so a test can see that nothing changed.
    fn azimuth_folder(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut entries = BTreeMap::new();
        let dir = self.home.join(".azimuth");
        if dir.exists() {
            snapshot(&dir, &dir, Path::new("/nonexistent"), &mut entries);
        }
        entries
    }
}

/// Records every file, folder and link below `dir`, leaving out `skip`. A file is its bytes, a
/// link its target, a folder an empty entry.
fn snapshot(base: &Path, dir: &Path, skip: &Path, entries: &mut BTreeMap<PathBuf, Vec<u8>>) {
    let Ok(read) = fs::read_dir(dir) else { return };
    for entry in read.flatten() {
        let path = entry.path();
        if path == skip {
            continue;
        }
        let relative = path.strip_prefix(base).unwrap().to_path_buf();
        let meta = fs::symlink_metadata(&path).unwrap();
        if meta.file_type().is_symlink() {
            entries.insert(relative, format!("link -> {}", fs::read_link(&path).unwrap().display()).into_bytes());
        } else if meta.is_dir() {
            entries.insert(relative, Vec::new());
            snapshot(base, &path, skip, entries);
        } else {
            let mut bytes = fs::read(&path).unwrap_or_default();
            bytes.extend(format!(" mode {:o}", meta.permissions().mode()).into_bytes());
            entries.insert(relative, bytes);
        }
    }
}

/// The listing of the real `~/.azimuth`, or `None` when it does not exist.
fn real_home_azimuth() -> Option<Vec<String>> {
    let home = std::env::var("HOME").ok()?;
    let mut names: Vec<String> = fs::read_dir(Path::new(&home).join(".azimuth"))
        .ok()?
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    Some(names)
}

fn succeeds(output: &Output) {
    assert_eq!(output.status, 0, "the install failed:\n{}", output.text());
}

fn fails(output: &Output) {
    assert_ne!(output.status, 0, "the install did not fail:\n{}", output.text());
}

/// Asserts that the version is installed with the bytes of its file for the target.
fn has_installed(machine: &Machine, version: &str, target: &str) {
    let path = machine.installed(version);
    assert_eq!(
        fs::read_to_string(&path).unwrap_or_else(|_| panic!("{} is not installed", path.display())),
        binary(version, target),
        "{} holds another file",
        path.display()
    );
}

fn links_to(machine: &Machine, version: &str) {
    assert_eq!(machine.link_target(), Some(machine.installed(version)), "the link does not point at {version}");
}

fn installed_nothing(machine: &Machine) {
    let versions = machine.home.join(".azimuth/versions");
    let installed: Vec<_> = fs::read_dir(&versions).map(|read| read.flatten().map(|entry| entry.path()).collect()).unwrap_or_default();
    assert!(installed.is_empty(), "the script installed {installed:?}");
    assert!(fs::symlink_metadata(machine.link()).is_err(), "the script wrote the link");
}

fn two_releases() -> Machine {
    let machine = Machine::new();
    machine.publish(FIRST);
    machine.publish(SECOND);
    machine.set_latest(SECOND);
    machine
}

/// The text the script prints on standard error, as the refusal of a missing line.
const LINE_TO_ADD: &str = "payouts = \"<the folder of a checkout of payouts>\"";

impl Machine {
    /// The model checkout beside the code repository: a git repository `payouts` with the project
    /// file of the payouts project pinning `version`.
    fn model_pinning(&self, version: &str) -> PathBuf {
        let model = self.root.join("payouts");
        fs::create_dir_all(model.join("azimuth")).unwrap();
        fs::write(
            model.join("azimuth/project.toml"),
            format!("cli = \"{version}\"\n\n[[repository]]\nname = \"payouts\"\ntarget = \"main\"\n\n[[repository]]\nname = \"payouts-cli\"\ntarget = \"main\"\n\n[[area]]\nname = \"api\"\nrepository = \"payouts\"\n\n[[area]]\nname = \"cli\"\nrepository = \"payouts-cli\"\n"),
        )
        .unwrap();
        fs::write(model.join("azimuth/repository.toml"), "model_repository = \"payouts\"\nname = \"payouts\"\n\n[[area]]\nname = \"api\"\nmounts = [\".\"]\n").unwrap();
        model
    }

    /// The code repository: a git repository with its own `azimuth/repository.toml` and no project
    /// file. `checkouts` is the content of its `.azimuth/checkouts.toml`, when it has one.
    fn code_repository(&self, checkouts: Option<&str>) {
        self.git_repository();
        fs::create_dir_all(self.work.join("azimuth")).unwrap();
        fs::write(
            self.work.join("azimuth/repository.toml"),
            "model_repository = \"payouts\"\nname = \"payouts-cli\"\n\n[[area]]\nname = \"cli\"\nmounts = [\".\"]\n",
        )
        .unwrap();
        if let Some(text) = checkouts {
            fs::create_dir_all(self.work.join(".azimuth")).unwrap();
            fs::write(self.work.join(".azimuth/checkouts.toml"), text).unwrap();
        }
    }
}

/// Two releases, a model checkout pinning `FIRST` and a code repository that names it.
fn code_repository_pinning_first() -> Machine {
    let machine = two_releases();
    machine.model_pinning(FIRST);
    machine.code_repository(Some("payouts = \"../payouts\"\n"));
    machine
}

// behavior-several-repositories: In a code repository the script takes the version from the pin in the project file of the model checkout
#[test]
fn a_code_repository_takes_the_pin_of_its_model_checkout() {
    let machine = code_repository_pinning_first();
    succeeds(&machine.install());
    has_installed(&machine, FIRST, MAC_TARGET);
    links_to(&machine, FIRST);
    assert!(!machine.installed(SECOND).exists(), "the latest release was installed too");
}

// behavior-several-repositories: It reads the pin at the root of the model checkout
#[test]
fn it_reads_the_pin_at_the_root_of_the_model_checkout() {
    let machine = code_repository_pinning_first();
    let decoy = machine.root.join("payouts/azimuth/other");
    fs::create_dir_all(&decoy).unwrap();
    fs::write(decoy.join("project.toml"), format!("cli = \"{SECOND}\"\n")).unwrap();
    succeeds(&machine.install());
    has_installed(&machine, FIRST, MAC_TARGET);
}

// behavior-several-repositories: It reads the pin at the root of the model checkout also when the script is started in a subfolder of the code repository
#[test]
fn it_reads_the_pin_at_the_root_when_started_in_a_subfolder() {
    let machine = code_repository_pinning_first();
    succeeds(&machine.install_in("cli/deep"));
    has_installed(&machine, FIRST, MAC_TARGET);
}

// behavior-several-repositories: A relative path in `.azimuth/checkouts.toml` is counted from the code repository's root, also when the script is started in a subfolder
#[test]
fn a_relative_path_is_counted_from_the_code_repositorys_root() {
    let machine = two_releases();
    let model = machine.model_pinning(FIRST);
    fs::create_dir_all(machine.root.join("models")).unwrap();
    fs::rename(&model, machine.root.join("models/payouts-main")).unwrap();
    machine.code_repository(Some("payouts = \"../models/payouts-main\"\n"));
    succeeds(&machine.install_in("a/b/c"));
    has_installed(&machine, FIRST, MAC_TARGET);
}

// behavior-several-repositories: In a repository with `azimuth/repository.toml` and no project file the script never takes the latest release
#[test]
fn a_code_repository_never_takes_the_latest_release() {
    let machine = two_releases();
    machine.code_repository(None);
    fails(&machine.install());
    assert!(!machine.installed(SECOND).exists(), "the latest release was installed");
    installed_nothing(&machine);
}

// behavior-several-repositories: Without the model repository's entry in `.azimuth/checkouts.toml` the script stops
#[test]
fn without_the_entry_of_the_model_the_script_stops() {
    let machine = two_releases();
    machine.model_pinning(FIRST);
    machine.code_repository(None);
    let output = machine.install();
    assert_eq!(output.status, 1, "{}", output.text());
    installed_nothing(&machine);
}

// behavior-several-repositories: Then it prints the line to add
#[test]
fn then_it_prints_the_line_to_add() {
    let machine = two_releases();
    machine.model_pinning(FIRST);
    machine.code_repository(None);
    let output = machine.install();
    assert_eq!(output.status, 1, "{}", output.text());
    assert!(output.stderr.lines().any(|line| line.trim() == LINE_TO_ADD), "{}", output.stderr);
    assert!(!output.stdout.contains(LINE_TO_ADD), "the line is printed on standard output:\n{}", output.stdout);
}

// behavior-several-repositories: In a model repository the script reads the pin from `azimuth/project.toml` at the root of the git repository, also from a subfolder
#[test]
fn in_a_model_repository_the_pin_is_read_at_the_root_also_from_a_subfolder() {
    let machine = two_releases();
    machine.git_repository();
    machine.pin(FIRST);
    succeeds(&machine.install_in("api/payouts"));
    has_installed(&machine, FIRST, MAC_TARGET);
}

// behavior-several-repositories: In a folder with neither `azimuth/repository.toml` nor a project file the script takes the latest release
#[test]
fn in_a_folder_with_neither_file_the_script_takes_the_latest_release() {
    let machine = two_releases();
    machine.git_repository();
    succeeds(&machine.install());
    has_installed(&machine, SECOND, MAC_TARGET);
    links_to(&machine, SECOND);
}

// behavior-several-repositories: The install line is the same in a code repository and in the model repository
#[test]
fn the_install_line_is_the_same_text_in_a_code_repository_and_in_the_model_repository() {
    // The line is the script piped into `sh`: one script for both, whatever the repository.
    let in_a_code_repository = code_repository_pinning_first();
    let in_the_model_repository = two_releases();
    in_the_model_repository.git_repository();
    in_the_model_repository.pin(FIRST);
    succeeds(&in_a_code_repository.install());
    succeeds(&in_the_model_repository.install());
    has_installed(&in_a_code_repository, FIRST, MAC_TARGET);
    has_installed(&in_the_model_repository, FIRST, MAC_TARGET);
}

// behavior-several-repositories: The pin stays the only place that names a version
#[test]
fn the_pin_stays_the_only_place_that_names_a_version() {
    let machine = code_repository_pinning_first();
    let before = machine.root.join("payouts-cli");
    succeeds(&machine.install());
    has_installed(&machine, FIRST, MAC_TARGET);
    for entry in files_under(&before) {
        if entry.components().any(|part| part.as_os_str() == ".git") {
            continue;
        }
        let text = fs::read_to_string(&entry).unwrap_or_default();
        assert!(!text.contains(FIRST), "{} names the version {FIRST}", entry.display());
    }
}

// behavior-several-repositories: With the code repository in `payouts-cli` and the model in `payouts` inside one folder, `payouts = "../payouts"` in `.azimuth/checkouts.toml` names the model from the code repository's root
#[test]
fn the_script_finds_the_sibling_model_from_the_code_repositorys_root() {
    let machine = code_repository_pinning_first();
    assert_eq!(machine.work.parent(), machine.root.join("payouts").parent());
    succeeds(&machine.install());
    has_installed(&machine, FIRST, MAC_TARGET);
}

// behavior-several-repositories: With that line the install script in the code repository reads the pin from the sibling model checkout
#[test]
fn the_script_reads_the_pin_from_the_sibling_model_checkout() {
    let machine = two_releases();
    machine.model_pinning(FIRST);
    machine.code_repository(Some("payouts = \"../payouts\"\n"));
    succeeds(&machine.install());
    has_installed(&machine, FIRST, MAC_TARGET);
    assert!(!machine.installed(SECOND).exists(), "the latest release was installed");
}
