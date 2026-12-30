//! The small table of the runners the CLI knows. It is how `azimuth init` sees a stack whose
//! adapter is absent, and the only knowledge of a stack the CLI carries.

use std::path::Path;

use crate::project::PROJECT_FILE;

pub struct Runner {
    /// The stack, as a person names it.
    pub stack: &'static str,
    /// File names that may be a project file of the runner.
    pub project_file_endings: &'static [&'static str],
    /// Text whose presence in such a project file shows that it references the runner.
    pub reference: &'static [&'static str],
    pub marker: &'static str,
    pub adapter: &'static str,
    /// The install command without its version, which is always this CLI's own.
    install_command: &'static str,
    /// An adapter that is a binary of the CLI's own release, so its version must be the CLI's.
    pub released_with_cli: bool,
}

/// How a suite names the adapter that is built into this CLI. It belongs to no stack, so `init`
/// never offers it and it has no install line.
pub const COMMAND_ADAPTER: [&str; 2] = ["azimuth", "command-adapter"];

const RUST_BUILDER: &str = "azimuth-graph-rust";

pub const RUNNERS: [Runner; 3] = [
    Runner {
        stack: ".NET with xUnit",
        project_file_endings: &[".csproj", ".fsproj", ".vbproj"],
        reference: &["include=\"xunit\"", "include=\"xunit.v3\""],
        marker: "[Trait(\"Check\", \"<id>\")]",
        adapter: "dotnet azimuth-xunit",
        install_command: "dotnet tool install --local --create-manifest-if-needed Azimuth.Xunit",
        released_with_cli: false,
    },
    Runner {
        stack: "Playwright",
        project_file_endings: &["package.json"],
        reference: &["@playwright/test"],
        marker: "@Check:<id>",
        adapter: "npx --no @azimuth-sh/playwright",
        install_command: "npm install --save-dev --save-exact @azimuth-sh/playwright",
        released_with_cli: false,
    },
    Runner {
        stack: "Rust with cargo test",
        project_file_endings: &["Cargo.toml"],
        reference: &[],
        marker: "/// Check: <id>",
        adapter: "azimuth-cargo",
        install_command: crate::output::INSTALL_COMMAND,
        released_with_cli: true,
    },
];

impl Runner {
    /// The CLI and its adapters are released together under one version, and the version must be
    /// named, because without it `dotnet` skips a pre-release.
    pub fn install_line(&self) -> String {
        if self.released_with_cli {
            // One script installs the CLI and this adapter, and it reads the version from the project file.
            self.install_command.to_string()
        } else if self.project_file_endings == ["package.json"] {
            format!("{}@{}", self.install_command, crate::VERSION)
        } else {
            format!("{} --version {}", self.install_command, crate::VERSION)
        }
    }

    /// Whether a file of the tree shows that the stack exists. `root` is the root of the repository,
    /// for a stack that is shown by the files beside its project file.
    pub fn recognizes(&self, root: &Path, path: &str, text: &str) -> bool {
        if !self.project_file_endings.iter().any(|ending| path.ends_with(ending)) {
            return false;
        }
        if self.released_with_cli {
            return path.rsplit('/').next() == Some("Cargo.toml") && Self::is_package_with_tests(&root.join(path), text);
        }
        if self.project_file_endings == ["package.json"] {
            return path.rsplit('/').next() == Some("package.json")
                && self.reference.iter().any(|package| Self::lists_package(text, package));
        }
        let text = text.to_lowercase();
        self.reference.iter().any(|reference| text.contains(reference))
    }

    pub fn lists_adapter(&self, path: &str, text: &str) -> bool {
        path.rsplit('/').next() == Some("package.json")
            && self.adapter.strip_prefix("npx --no ").is_some_and(|package| Self::lists_package(text, package))
    }

    /// A `[package]` that has a `tests/` folder or a `#[cfg(test)]` module.
    fn is_package_with_tests(manifest_path: &Path, text: &str) -> bool {
        let Ok(manifest) = text.parse::<toml::Table>() else {
            return false;
        };
        let Some(folder) = manifest_path.parent() else {
            return false;
        };
        manifest.contains_key("package") && (folder.join("tests").is_dir() || Self::has_test_module(&folder.join("src")))
    }

    fn has_test_module(folder: &Path) -> bool {
        let Ok(entries) = std::fs::read_dir(folder) else {
            return false;
        };
        entries.filter_map(Result::ok).any(|entry| {
            let path = entry.path();
            if path.is_dir() {
                Self::has_test_module(&path)
            } else {
                path.extension().is_some_and(|extension| extension == "rs")
                    && std::fs::read_to_string(&path).is_ok_and(|text| text.contains("#[cfg(test)]"))
            }
        })
    }

    fn lists_package(text: &str, package: &str) -> bool {
        let Ok(manifest) = serde_json::from_str::<serde_json::Value>(text) else {
            return false;
        };
        ["dependencies", "devDependencies"].iter().any(|section| manifest[section].get(package).is_some())
    }
}

/// The file of the tree that pins the adapter of a suite whose folder is `folder`, when the
/// adapter is one that the CLI knows the pin of. `holds` says whether the tree has a path, and
/// `read` gives the text of one.
pub fn pin_file(adapter: &str, folder: &str, holds: &dyn Fn(&str) -> bool, read: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let words: Vec<&str> = adapter.split(' ').filter(|word| !word.is_empty()).collect();
    if words.starts_with(&COMMAND_ADAPTER) {
        return Some(PROJECT_FILE.to_string());
    }
    let runner = known(adapter)?;
    if runner.released_with_cli {
        return Some(PROJECT_FILE.to_string());
    }
    let mut above = Vec::new();
    let mut at = folder.trim_start_matches('.').trim_start_matches('/');
    while !at.is_empty() {
        above.push(format!("{at}/"));
        at = at.rsplit_once('/').map_or("", |(parent, _)| parent);
    }
    above.push(String::new());
    if runner.project_file_endings == ["package.json"] {
        above
            .iter()
            .map(|folder| format!("{folder}package.json"))
            .find(|path| holds(path) && read(path).is_some_and(|text| runner.lists_adapter(path, &text)))
    } else {
        above.iter().map(|folder| format!("{folder}.config/dotnet-tools.json")).find(|path| holds(path))
    }
}

/// The install line of a known adapter command.
pub fn install_line(adapter: &str) -> Option<String> {
    known(adapter).map(Runner::install_line)
}

/// Whether a program is a binary of the CLI's own release, an adapter or a graph builder, so its
/// version must be the CLI's.
pub fn released_with_cli(program: &str) -> bool {
    program == RUST_BUILDER || known(program).is_some_and(|runner| runner.released_with_cli)
}

/// The install line of a graph builder of the CLI's own.
pub fn builder_install_line(command: &str) -> Option<String> {
    let words: Vec<&str> = command.split(' ').filter(|word| !word.is_empty()).collect();
    let version = crate::VERSION;
    match words.as_slice() {
        ["dotnet", "azimuth-graph-dotnet", ..] => Some(format!("dotnet tool install --local --create-manifest-if-needed Azimuth.Graph.DotNet --version {version}")),
        ["npx", "--no", "@azimuth-sh/graph-typescript", ..] => Some(format!("npm install --save-dev --save-exact @azimuth-sh/graph-typescript@{version}")),
        // It comes with the CLI, so the CLI's own script installs it.
        [RUST_BUILDER, ..] => Some(crate::output::INSTALL_COMMAND.to_string()),
        _ => None,
    }
}

/// The runner whose adapter command the words begin with.
pub fn known(adapter: &str) -> Option<&'static Runner> {
    let words: Vec<&str> = adapter.split(' ').filter(|word| !word.is_empty()).collect();
    RUNNERS.iter().find(|runner| words.starts_with(&runner.adapter.split(' ').collect::<Vec<_>>()))
}
