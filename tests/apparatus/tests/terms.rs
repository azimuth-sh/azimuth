//! Tests of the term registry, `docs/terms.toml`, and of the vocabulary tables of the design that
//! are generated from it.

use std::fs;
use std::path::PathBuf;

use azimuth_tests::docs_dir;
use azimuth_tests::terms::{self, Registry, Term, WRITE_VARIABLE};
use tempfile::TempDir;

const REGISTRY: &str = r#"
[[vocabulary]]
name = "Requirements"
words = "Capability, Check"
defined_by = "Azimuth, fixed"

[[vocabulary]]
name = "Structure"
words = "For example slice, endpoint, shared helper, harness"
defined_by = "A structure profile"

[[table]]
heading = "The words"
columns = ["Word", "Meaning"]
keys = ["word", "meaning"]

[[table]]
heading = "Three vocabularies"
columns = ["Role", "Meaning for planning", "Example"]
keys = ["word", "meaning", "example"]

[[table]]
heading = "Runners"
columns = ["Word", "What it is", "Answers"]
keys = ["word", "meaning", "answers"]

[[term]]
table = "The words"
word = "Capability"
meaning = "A group of Requirements"
vocabulary = "Requirements"

[[term]]
table = "The words"
word = "Check"
meaning = "A claim about a Scenario"
vocabulary = "Requirements"

[[term]]
table = "Three vocabularies"
word = "operation"
meaning = "the code of one operation; an input, through its link"
example = "`ApprovePayout`, the handler of `POST /api/payouts/{id}/approve`"

[[term]]
table = "Runners"
word = "Agent"
meaning = "a model session: model, effort"
answers = "who did the work"

[[term]]
table = "Runners"
word = "Role"
meaning = "what that session does in one task"
answers = "what it did"
"#;

const DESIGN: &str = r#"# A design

## The words

Prose before the table.

| Word | Meaning |
| --- | --- |
| Capability | A group of Requirements |
| Check | A claim about a Scenario |

Prose after the table, with `| Word |` in it.

```toml
# Not a heading
| Word | Meaning |
| --- | --- |
| fenced | not a table of the design |
```

### Three vocabularies

| Vocabulary | Words | Who defines it |
| --- | --- | --- |
| Requirements | Capability, Check | Azimuth, fixed |
| Structure | For example slice, endpoint, shared helper, harness | A structure profile |

| Role | Meaning for planning | Example |
| --- | --- | --- |
| operation | the code of one operation; an input, through its link | `ApprovePayout`, the handler of `POST /api/payouts/{id}/approve` |

### Outcomes

| Outcome | When |
| --- | --- |
| Passed | Every step held |

### Runners

| Word | What it is | Answers |
| --- | --- | --- |
| Agent | a model session: model, effort | who did the work |
| Role | what that session does in one task | what it did |

The last line.
"#;

fn registry(text: &str) -> Registry {
    terms::parse(text).unwrap_or_else(|problem| panic!("the registry does not parse: {problem}"))
}

fn changed(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from:?} must occur once");
    text.replace(from, to)
}

fn term<'a>(registry: &'a Registry, table: &str, word: &str) -> &'a Term {
    let found: Vec<&Term> = registry
        .terms
        .iter()
        .filter(|term| term.table == table && term.word == word)
        .collect();
    assert_eq!(found.len(), 1, "entries for {word:?} of {table:?}");
    found[0]
}

fn assert_one_difference_names(design: &str, registry_text: &str, table: &str, word: &str) {
    let differences = terms::differences(design, &registry(registry_text));
    assert_eq!(differences.len(), 1, "{differences:#?}");
    assert!(
        differences[0].contains(table) && differences[0].contains(word),
        "the difference names neither {table:?} nor {word:?}: {}",
        differences[0]
    );
}

fn files(design: &str, registry_text: &str) -> (TempDir, PathBuf, PathBuf) {
    let folder = TempDir::new().unwrap();
    let design_path = folder.path().join("design.md");
    let registry_path = folder.path().join("terms.toml");
    fs::write(&design_path, design).unwrap();
    fs::write(&registry_path, registry_text).unwrap();
    (folder, design_path, registry_path)
}

fn real_registry() -> Registry {
    registry(&fs::read_to_string(docs_dir().join("terms.toml")).expect("docs/terms.toml"))
}

/// The only test that touches the real `docs/design.md`, so that writing it races with no reader.
// behavior-alpha-14-names: `docs/terms.toml` holds one entry for each row of a "Word" or "Role" table of the design
// behavior-alpha-14-names: The table under "Three vocabularies" is built from the vocabularies of the registry
// behavior-alpha-14-names: A test fails when a vocabulary table of the design differs from the registry
// behavior-alpha-14-names: Run with `AZIMUTH_WRITE_TERMS=1`, that test writes the tables from the registry
#[test]
fn the_vocabulary_tables_of_the_design_are_those_of_the_registry() {
    let variable = std::env::var(WRITE_VARIABLE).ok();
    let outcome = terms::compare_or_write(
        &docs_dir().join("design.md"),
        &docs_dir().join("terms.toml"),
        variable.as_deref(),
    );
    if let Err(problem) = outcome {
        panic!("{problem}");
    }
    let design = fs::read_to_string(docs_dir().join("design.md")).unwrap();
    assert!(
        terms::write_tables(&design, &real_registry()).unwrap() == design,
        "writing the tables of docs/terms.toml would still change docs/design.md"
    );
}

// behavior-alpha-14-names: `docs/terms.toml` holds one entry for each row of a "Word" or "Role" table of the design
#[test]
fn each_row_of_a_word_or_role_table_has_its_entry() {
    assert_eq!(
        terms::differences(DESIGN, &registry(REGISTRY)),
        Vec::<String>::new()
    );

    let row_without_entry = changed(
        DESIGN,
        "| Check | A claim about a Scenario |\n",
        "| Check | A claim about a Scenario |\n| Lane | A queue |\n",
    );
    assert_one_difference_names(&row_without_entry, REGISTRY, "The words", "Lane");

    let row_of_a_role_table_without_entry = changed(
        DESIGN,
        "/approve` |\n",
        "/approve` |\n| shared | code of several capabilities | the money type |\n",
    );
    assert_one_difference_names(
        &row_of_a_role_table_without_entry,
        REGISTRY,
        "Three vocabularies",
        "shared",
    );

    let entry_without_row = changed(DESIGN, "| Check | A claim about a Scenario |\n", "");
    assert_one_difference_names(&entry_without_row, REGISTRY, "The words", "Check");

    let table_the_registry_lacks = changed(
        DESIGN,
        "The last line.\n",
        "## Validity\n\n| Word | Meaning |\n| --- | --- |\n| Owed | No valid result |\n",
    );
    let differences = terms::differences(&table_the_registry_lacks, &registry(REGISTRY));
    assert!(
        differences
            .iter()
            .any(|difference| difference.contains("Validity")),
        "{differences:#?}"
    );
}

// behavior-alpha-14-names: `docs/terms.toml` holds one entry for each row of a "Word" or "Role" table of the design
#[test]
fn a_body_row_that_starts_with_role_is_an_entry_of_its_table() {
    let registry = registry(REGISTRY);
    assert_eq!(
        term(&registry, "Runners", "Role").meaning,
        "what that session does in one task"
    );
    assert_eq!(terms::differences(DESIGN, &registry), Vec::<String>::new());

    let without_the_row = changed(
        DESIGN,
        "| Role | what that session does in one task | what it did |\n",
        "",
    );
    assert_one_difference_names(&without_the_row, REGISTRY, "Runners", "Role");
}

// behavior-alpha-14-names: An entry of `docs/terms.toml` holds the word, its meaning, its table, its vocabulary where it has one, and its example where the table has an example column
#[test]
fn an_entry_holds_its_word_meaning_table_vocabulary_and_example() {
    let registry = registry(REGISTRY);

    let check = term(&registry, "The words", "Check");
    assert_eq!(check.meaning, "A claim about a Scenario");
    assert_eq!(check.vocabulary.as_deref(), Some("Requirements"));
    assert_eq!(check.example, None);

    let operation = term(&registry, "Three vocabularies", "operation");
    assert_eq!(
        operation.meaning,
        "the code of one operation; an input, through its link"
    );
    assert_eq!(operation.vocabulary, None);
    assert_eq!(
        operation.example.as_deref(),
        Some("`ApprovePayout`, the handler of `POST /api/payouts/{id}/approve`")
    );
}

// behavior-alpha-14-names: An entry of `docs/terms.toml` holds the word, its meaning, its table, its vocabulary where it has one, and its example where the table has an example column
#[test]
fn the_entries_of_the_repository_hold_their_vocabulary_and_example() {
    let registry = real_registry();

    let suite = term(&registry, "Suite, launch, adapter", "Suite");
    assert_eq!(suite.meaning, "Declared. One test project by default");
    assert_eq!(suite.vocabulary.as_deref(), Some("Planning"));
    let launch = term(&registry, "Suite, launch, adapter", "Launch");
    assert_eq!(launch.vocabulary.as_deref(), Some("Planning"));
    for word in ["Capability", "Requirement", "Scenario", "Check"] {
        assert_eq!(
            term(&registry, "The words of intent", word)
                .vocabulary
                .as_deref(),
            Some("Requirements"),
            "{word}"
        );
    }

    for entry in &registry.terms {
        let table = registry
            .tables
            .iter()
            .find(|table| table.heading == entry.table)
            .unwrap_or_else(|| panic!("{}: no table {:?}", entry.word, entry.table));
        let has_example_column = table
            .columns
            .iter()
            .any(|column| column == "Example" || column == "Examples");
        assert_eq!(
            entry.example.is_some(),
            has_example_column,
            "{} of {}",
            entry.word,
            entry.table
        );
        if let Some(name) = &entry.vocabulary {
            assert!(
                registry
                    .vocabularies
                    .iter()
                    .any(|vocabulary| &vocabulary.name == name),
                "{}: the registry lists no vocabulary {name:?}",
                entry.word
            );
        }
    }
}

// behavior-alpha-14-names: The table under "Three vocabularies" is built from the vocabularies of the registry
#[test]
fn the_vocabularies_table_is_built_from_the_vocabularies_of_the_registry() {
    let with_a_third = changed(
        REGISTRY,
        "defined_by = \"A structure profile\"\n",
        "defined_by = \"A structure profile\"\n\n[[vocabulary]]\nname = \"Planning\"\nwords = \"Suite, launch\"\ndefined_by = \"Azimuth, fixed\"\n",
    );
    let written = terms::write_tables(DESIGN, &registry(&with_a_third)).unwrap();
    assert_eq!(
        written,
        changed(
            DESIGN,
            "| A structure profile |\n",
            "| A structure profile |\n| Planning | Suite, launch | Azimuth, fixed |\n",
        )
    );

    let other_words = changed(
        DESIGN,
        "| Requirements | Capability, Check |",
        "| Requirements | Capability |",
    );
    assert_one_difference_names(&other_words, REGISTRY, "Three vocabularies", "Requirements");
}

// behavior-alpha-14-names: A test fails when a vocabulary table of the design differs from the registry
#[test]
fn a_changed_cell_is_a_difference_that_names_the_table_and_the_word() {
    for (from, to, table, word) in [
        (
            "| A claim about a Scenario |",
            "| A claim |",
            "The words",
            "Check",
        ),
        (
            "/approve` |",
            "/reject` |",
            "Three vocabularies",
            "operation",
        ),
        ("| who did the work |", "| who did it |", "Runners", "Agent"),
    ] {
        assert_one_difference_names(&changed(DESIGN, from, to), REGISTRY, table, word);
    }
}

// behavior-alpha-14-names: A test fails when a vocabulary table of the design differs from the registry
#[test]
fn moved_rows_and_a_changed_header_are_differences() {
    let moved = changed(
        DESIGN,
        "| Capability | A group of Requirements |\n| Check | A claim about a Scenario |\n",
        "| Check | A claim about a Scenario |\n| Capability | A group of Requirements |\n",
    );
    let header = changed(DESIGN, "| Meaning for planning |", "| Meaning |");
    for design in [moved, header] {
        assert!(!terms::differences(&design, &registry(REGISTRY)).is_empty());
    }
}

// behavior-alpha-14-names: A test fails when a vocabulary table of the design differs from the registry
#[test]
fn without_the_variable_a_difference_fails_and_no_file_changes() {
    let design = changed(DESIGN, "| A claim about a Scenario |", "| A claim |");
    for variable in [None, Some(""), Some("0")] {
        let (_folder, design_path, registry_path) = files(&design, REGISTRY);
        let problem = terms::compare_or_write(&design_path, &registry_path, variable)
            .expect_err("a table differs from the registry");
        for named in ["The words", "Check", "AZIMUTH_WRITE_TERMS=1"] {
            assert!(problem.contains(named), "{named:?} is not in: {problem}");
        }
        assert_eq!(fs::read_to_string(&design_path).unwrap(), design);
        assert_eq!(fs::read_to_string(&registry_path).unwrap(), REGISTRY);
    }
}

// behavior-alpha-14-names: Run with `AZIMUTH_WRITE_TERMS=1`, that test writes the tables from the registry
#[test]
fn with_the_variable_set_to_1_the_tables_are_written_into_the_design() {
    assert_eq!(WRITE_VARIABLE, "AZIMUTH_WRITE_TERMS");
    let edited = changed(
        REGISTRY,
        "meaning = \"A claim about a Scenario\"",
        "meaning = \"A claim, verified by tests\"",
    );
    let (_folder, design_path, registry_path) = files(DESIGN, &edited);

    terms::compare_or_write(&design_path, &registry_path, Some("1")).unwrap();

    assert_eq!(
        fs::read_to_string(&design_path).unwrap(),
        changed(
            DESIGN,
            "| A claim about a Scenario |",
            "| A claim, verified by tests |"
        )
    );
    assert_eq!(fs::read_to_string(&registry_path).unwrap(), edited);
    terms::compare_or_write(&design_path, &registry_path, None).unwrap();
}

// behavior-alpha-14-names: Run with `AZIMUTH_WRITE_TERMS=1`, that test writes the tables from the registry
#[test]
fn writing_replaces_the_vocabulary_tables_and_leaves_every_other_line() {
    let stale = changed(
        DESIGN,
        "| Capability | A group of Requirements |\n| Check | A claim about a Scenario |\n",
        "| Check | stale |\n| Gone | a row with no entry |\n",
    );
    let stale = changed(&stale, "| Meaning for planning |", "| Stale title |");
    let stale = changed(
        &stale,
        "| Requirements | Capability, Check | Azimuth, fixed |\n",
        "",
    );
    let stale = changed(
        &stale,
        "| Role | what that session does in one task | what it did |\n",
        "",
    );

    assert_eq!(
        terms::write_tables(&stale, &registry(REGISTRY)).unwrap(),
        DESIGN
    );
    assert_eq!(
        terms::write_tables(DESIGN, &registry(REGISTRY)).unwrap(),
        DESIGN
    );
}
