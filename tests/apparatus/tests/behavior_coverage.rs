//! Fails while a row of a behavior list under `docs/increments/` has no test that names it. A test
//! names its row with a line `// behavior: <the exact behavior text of the row>` beside it. Rows
//! in a section that a pushed tag or a later increment proves need no test.
//! Increment 2 uses `// behavior-2:` so a shared sentence in increment 1 cannot silently cover a new adapter.
//! Its follow-ups use `// behavior-2-follow-up:`, `// behavior-2-initiative-skill:` and
//! `// behavior-2-exploration-skill:` for the same reason.
//! Keys in the model use `// behavior-contexts-keys:` for their accepted list.
//! Conditions in the model use `// behavior-contexts-conditions:` for theirs.
//! Started components in the model use `// behavior-contexts-components:` for theirs.
//! Launches on the sample use `// behavior-contexts-launches:` for theirs.
//! Records of launches use `// behavior-contexts-launch-records:` for theirs.
//! The .NET context library uses `// behavior-contexts-library-dotnet:` for its accepted list.
//! The Node context library uses `// behavior-contexts-library-node:` for its accepted list.
//! Contexts in process use `// behavior-contexts-in-process:` for their accepted list.
//! The libraries in the release use `// behavior-contexts-libraries-release:` for their accepted list.
//! Launches through Playwright use `// behavior-contexts-launches-through-playwright:` for theirs.
//! The adapter for `cargo test` uses `// behavior-cargo:` for its accepted list.
//! Projects of several repositories use `// behavior-several-repositories:` for their accepted list.
//! A Check naming its suite uses `// behavior-check-names-its-suite:` for its accepted list.
//! Patterns use `// behavior-patterns:` for their accepted list.
//! The names and declarations of alpha.14 use `// behavior-alpha-14-names:` for theirs.
//! Mechanisms and the realization of alpha.14 use `// behavior-alpha-14-mechanisms:` for theirs.
//! Structure without planning in alpha.14 uses `// behavior-alpha-14-structure:` for its list.
//! The Rust graph builder uses `// behavior-graph-builder-rust:` for its list.
//! The .NET graph builder uses `// behavior-graph-builder-dotnet:` for its list.
//! Library areas use `// behavior-library-areas:` for their accepted list.
//! Planning with facts in alpha.14 uses `// behavior-alpha-14-planning:` for its list.
//! Intent, initiatives and views in alpha.14 use `// behavior-alpha-14-intent-and-views:` for their list.
//! Reviews and lint against the graph in alpha.14 use `// behavior-alpha-14-reviews:` for their list.
//! Rows of prose need no annotation, and an annotation naming one is an error.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use azimuth_tests::{behavior_rows, RowKind};

#[test]
fn every_behavior_of_the_increment_has_a_test() {
    let all_rows = behavior_rows();
    let rows: Vec<_> = all_rows
        .iter()
        .filter(|row| row.needs_test)
        .collect();
    let tests_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut named = BTreeSet::new();
    for entry in fs::read_dir(&tests_dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "rs") {
            let source = fs::read_to_string(&path).unwrap();
            let lines: Vec<_> = source.lines().collect();
            for (index, line) in lines.iter().enumerate() {
                if line.trim_start().starts_with("// behavior:")
                    || line.trim_start().starts_with("// behavior-2:")
                    || line.trim_start().starts_with("// behavior-2-follow-up:")
                    || line.trim_start().starts_with("// behavior-2-initiative-skill:")
                    || line.trim_start().starts_with("// behavior-2-exploration-skill:")
                    || line.trim_start().starts_with("// behavior-cargo:")
                    || line
                        .trim_start()
                        .starts_with("// behavior-several-repositories:")
                    || line
                        .trim_start()
                        .starts_with("// behavior-check-names-its-suite:")
                    || line.trim_start().starts_with("// behavior-patterns:")
                    || line.trim_start().starts_with("// behavior-alpha-14-names:")
                    || line.trim_start().starts_with("// behavior-alpha-14-mechanisms:")
                    || line.trim_start().starts_with("// behavior-alpha-14-structure:")
                    || line.trim_start().starts_with("// behavior-graph-builder-rust:")
                    || line.trim_start().starts_with("// behavior-graph-builder-dotnet:")
                    || line.trim_start().starts_with("// behavior-library-areas:")
                    || line.trim_start().starts_with("// behavior-alpha-14-planning:")
                    || line
                        .trim_start()
                        .starts_with("// behavior-alpha-14-intent-and-views:")
                    || line.trim_start().starts_with("// behavior-alpha-14-reviews:")
                    || line.trim_start().starts_with("// behavior-contexts-keys:")
                    || line.trim_start().starts_with("// behavior-contexts-conditions:")
                    || line.trim_start().starts_with("// behavior-contexts-components:")
                    || line.trim_start().starts_with("// behavior-contexts-launches:")
                    || line.trim_start().starts_with("// behavior-contexts-launch-records:")
                    || line.trim_start().starts_with("// behavior-contexts-library-dotnet:")
                    || line.trim_start().starts_with("// behavior-contexts-library-node:")
                    || line.trim_start().starts_with("// behavior-contexts-in-process:")
                    || line
                        .trim_start()
                        .starts_with("// behavior-contexts-libraries-release:")
                    || line
                        .trim_start()
                        .starts_with("// behavior-contexts-launches-through-playwright:")
                {
                    let mut next = index + 1;
                    while next < lines.len()
                        && (lines[next].trim_start().starts_with("// behavior:")
                            || lines[next].trim_start().starts_with("// behavior-2:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-2-follow-up:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-2-initiative-skill:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-2-exploration-skill:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-cargo:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-several-repositories:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-check-names-its-suite:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-patterns:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-alpha-14-names:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-alpha-14-mechanisms:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-alpha-14-structure:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-graph-builder-rust:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-graph-builder-dotnet:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-alpha-14-planning:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-alpha-14-intent-and-views:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-alpha-14-reviews:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-library-areas:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-contexts-keys:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-contexts-conditions:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-contexts-components:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-contexts-launches:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-contexts-launch-records:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-contexts-library-dotnet:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-contexts-library-node:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-contexts-in-process:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-contexts-libraries-release:")
                            || lines[next]
                                .trim_start()
                                .starts_with("// behavior-contexts-launches-through-playwright:"))
                    {
                        next += 1;
                    }
                    let mut test_attribute = false;
                    while lines
                        .get(next)
                        .is_some_and(|line| line.trim().starts_with("#["))
                    {
                        test_attribute |= lines[next].trim() == "#[test]";
                        next += 1;
                    }
                    assert!(
                        test_attribute,
                        "{}:{}: behavior annotation is detached from a test",
                        path.display(),
                        index + 1
                    );
                    assert!(
                        lines
                            .get(next)
                            .is_some_and(|line| line.trim_start().starts_with("fn ")),
                        "{}:{}: test annotation has no function",
                        path.display(),
                        index + 1
                    );
                }
                if let Some(behavior) = line
                    .trim_start()
                    .strip_prefix("// behavior-contexts-launches-through-playwright: ")
                {
                    named.insert((
                        "increments/contexts-launches-through-playwright.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line
                    .trim_start()
                    .strip_prefix("// behavior-contexts-libraries-release: ")
                {
                    named.insert((
                        "increments/contexts-libraries-release.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-contexts-in-process: ")
                {
                    named.insert((
                        "increments/contexts-in-process.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-contexts-library-node: ")
                {
                    named.insert((
                        "increments/contexts-library-node.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-contexts-library-dotnet: ")
                {
                    named.insert((
                        "increments/contexts-library-dotnet.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-contexts-launch-records: ")
                {
                    named.insert((
                        "increments/contexts-launch-records.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-contexts-launches: ")
                {
                    named.insert((
                        "increments/contexts-launches.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-contexts-components: ")
                {
                    named.insert((
                        "increments/contexts-components.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-contexts-conditions: ")
                {
                    named.insert((
                        "increments/contexts-conditions.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-contexts-keys: ")
                {
                    named.insert((
                        "increments/contexts-keys.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-2-exploration-skill: ")
                {
                    named.insert((
                        "increments/2-exploration-skill.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-2-initiative-skill: ")
                {
                    named.insert((
                        "increments/2-initiative-skill.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-2-follow-up: ")
                {
                    named.insert((
                        "increments/2-follow-up.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-alpha-14-names: ")
                {
                    named.insert((
                        "increments/alpha-14-names.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-alpha-14-mechanisms: ")
                {
                    named.insert((
                        "increments/alpha-14-mechanisms.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-alpha-14-structure: ")
                {
                    named.insert((
                        "increments/alpha-14-structure.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-graph-builder-dotnet: ")
                {
                    named.insert((
                        "increments/graph-builder-dotnet.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-alpha-14-planning: ")
                {
                    named.insert((
                        "increments/alpha-14-planning.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line
                    .trim_start()
                    .strip_prefix("// behavior-alpha-14-intent-and-views: ")
                {
                    named.insert((
                        "increments/alpha-14-intent-and-views.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-alpha-14-reviews: ")
                {
                    named.insert((
                        "increments/alpha-14-reviews.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-library-areas: ")
                {
                    named.insert((
                        "increments/library-areas.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-graph-builder-rust: ")
                {
                    named.insert((
                        "increments/graph-builder-rust.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-patterns: ")
                {
                    named.insert((
                        "increments/patterns.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line
                    .trim_start()
                    .strip_prefix("// behavior-check-names-its-suite: ")
                {
                    named.insert((
                        "increments/check-names-its-suite.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line
                    .trim_start()
                    .strip_prefix("// behavior-several-repositories: ")
                {
                    named.insert((
                        "increments/several-repositories.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-cargo: ") {
                    named.insert((
                        "increments/cargo-test-adapter.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior-2: ") {
                    named.insert((
                        "increments/2.md".to_string(),
                        behavior.trim_end().to_string(),
                    ));
                } else if let Some(behavior) = line.trim_start().strip_prefix("// behavior: ") {
                    let behavior = behavior.trim_end();
                    for list in ["increments/1.md", "increments/release.md"] {
                        if rows
                            .iter()
                            .any(|row| row.list == list && row.behavior == behavior)
                        {
                            named.insert((list.to_string(), behavior.to_string()));
                        }
                    }
                    assert!(
                        rows.iter()
                            .any(|row| ["increments/1.md", "increments/release.md"]
                                .contains(&row.list.as_str())
                                && row.behavior == behavior),
                        "no earlier list names {behavior}"
                    );
                }
            }
        }
    }
    let known: BTreeSet<_> = rows
        .iter()
        .map(|row| (row.list.clone(), row.behavior.clone()))
        .collect();
    let uncovered: Vec<String> = rows
        .iter()
        .filter(|row| !named.contains(&(row.list.clone(), row.behavior.clone())))
        .map(|row| format!("[{} / {}] {}", row.list, row.section, row.behavior))
        .collect();
    let unknown: Vec<_> = named
        .iter()
        .filter(|behavior| !known.contains(*behavior))
        .collect();
    let prose_named: Vec<_> = all_rows
        .iter()
        .filter(|row| {
            row.kind == RowKind::Prose
                && named.contains(&(row.list.clone(), row.behavior.clone()))
        })
        .map(|row| format!("[{} / {}] {}", row.list, row.section, row.behavior))
        .collect();

    assert!(
        prose_named.is_empty(),
        "tests name rows of prose, which must not have word tests:\n{}",
        prose_named.join("\n")
    );
    assert!(
        unknown.is_empty(),
        "tests name behaviors that no list holds:\n{unknown:#?}"
    );
    assert!(
        uncovered.is_empty(),
        "{} of {} behaviors have no test:\n{}",
        uncovered.len(),
        rows.len(),
        uncovered.join("\n")
    );
}
