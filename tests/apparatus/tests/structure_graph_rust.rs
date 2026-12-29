//! What the core does with the `graph-1` fields that step R1 of docs/increments/graph-builder-rust.md
//! adds. The builder is `test-graph-builder`, which prints the document a test wrote.

use azimuth_tests::*;

fn tests_list() -> serde_json::Value {
    json!([
        { "unit": "Loans/LendTests", "file": "desk/LendTests.txt", "first_line": 3, "last_line": 9,
          "references": [{ "to": "Loans/Lend", "member": "Handle" }], "needs": [], "unread": [] },
        { "unit": "Loans/LendTests", "file": "desk/LendTests.txt", "first_line": 11, "last_line": 14,
          "references": [{ "to_file": "tools/Round.txt", "to_line": 4, "member": "Round" }], "needs": [], "unread": [] }
    ])
}

fn printed_tests() -> Vec<serde_json::Value> {
    let repo = Repo::desk_with_graph(&graph_document(json!({ "tests": tests_list() })));
    let output = repo.azimuth(&["structure", "facts", "--json"]);
    output.expect_status(0);
    let document = output.json();
    document["tests"]
        .as_array()
        .unwrap_or_else(|| panic!("no `tests`: {document:#}"))
        .clone()
}

// behavior-graph-builder-rust: `azimuth structure facts` lists under `tests` each test function of the Rust sample with its unit, its file and its first and last line
#[test]
fn facts_lists_each_test_of_the_document() {
    let printed = printed_tests();
    assert_eq!(printed.len(), 2, "{printed:#?}");
    for (entry, reported) in printed.iter().zip(tests_list().as_array().unwrap()) {
        assert_eq!(entry["area"], "all", "{entry:#}");
        for field in ["unit", "file", "first_line", "last_line"] {
            assert_eq!(entry[field], reported[field], "{field}: {entry:#}");
        }
    }
}

// behavior-graph-builder-rust: A reference of a Rust test into another area carries `to_file` and `to_line` in its entry of `tests`
#[test]
fn facts_keeps_the_place_of_a_test_reference_into_another_area() {
    let printed = printed_tests();
    let reference = &printed[1]["references"][0];
    assert_eq!(
        (&reference["to_file"], &reference["to_line"]),
        (&json!("tools/Round.txt"), &json!(4)),
        "{printed:#?}"
    );
}
