#![allow(dead_code)]
//! The sample's xUnit project whose tests host `api` inside the test process
//! (`tests/fixtures/link-tests`). The context library is packed once per test binary into a folder
//! feed, as a team gets it from a registry; its other packages come from the sources of the machine.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

use azimuth_tests::*;

pub const LINKS_SUITE: &str = "payouts/link-tests";

fn library_feed() -> &'static PathBuf {
    static FEED: OnceLock<PathBuf> = OnceLock::new();
    FEED.get_or_init(|| {
        let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../libraries/dotnet/Azimuth.Context/Azimuth.Context.csproj");
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let folder = binaries_dir().join(format!("azimuth-links-feed-{stamp}"));
        std::fs::create_dir_all(&folder).unwrap();
        let mut command = Command::new("dotnet");
        command
            .args(["pack", library.to_str().unwrap(), "--configuration", "Release", "--output"])
            .arg(folder.join("feed"))
            .arg("--artifacts-path")
            .arg(folder.join("artifacts"))
            .arg(format!("-p:Version={}", cli_version()));
        run_with_time_limit(command, Duration::from_secs(600), None).expect_status(0);
        folder.join("feed")
    })
}

/// Adds the project to a copy of the sample.
pub fn add_links_project(repo: &Repo) {
    let project = include_str!("../fixtures/link-tests/Api.LinkTests.csproj").replace("AZIMUTH_VERSION", &cli_version());
    repo.write(&format!("{LINKS_SUITE}/Api.LinkTests.csproj"), &project);
    repo.write(&format!("{LINKS_SUITE}/PayoutsApi.cs"), include_str!("../fixtures/link-tests/PayoutsApi.cs"));
    repo.write(&format!("{LINKS_SUITE}/LinkTests.cs"), include_str!("../fixtures/link-tests/LinkTests.cs"));
    repo.write(
        &format!("{LINKS_SUITE}/nuget.config"),
        &format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<configuration>\n  <packageSources>\n    <add key=\"azimuth-links\" value=\"{}\" />\n  </packageSources>\n</configuration>\n",
            library_feed().display()
        ),
    );
}
