//! What the core reads and prints of the `graph-1` fields that steps 21 and 23 of
//! docs/increments/graph-builder-dotnet.md add. The builder is `test-graph-builder`, which prints
//! the document a test wrote.

use azimuth_tests::*;
use serde_json::Value;

fn tests_of_the_desk() -> Value {
    json!([
        { "unit": "LendTests", "file": "desk/LendTests.txt", "first_line": 4, "last_line": 9,
          "references": [ { "to": "Loans/Lend", "member": "Handle" } ], "needs": [], "unread": [] },
        { "unit": "LendTests", "file": "desk/LendTests.txt", "first_line": 11, "last_line": 15,
          "references": [ { "to_file": "shared/Money.txt", "to_line": 3, "member": "Round" } ], "needs": [], "unread": [] }
    ])
}

fn printed(document: Value) -> Value {
    let repo = Repo::desk_with_graph(&graph_document(document));
    let output = repo.azimuth(&["structure", "facts", "--json"]);
    output.expect_status(0);
    output.json()
}

fn text_of(document: Value) -> String {
    let repo = Repo::desk_with_graph(&graph_document(document));
    let output = repo.azimuth(&["structure", "facts"]);
    output.expect_status(0);
    output.stdout.clone()
}

fn printed_tests() -> Vec<Value> {
    let document = printed(json!({ "tests": tests_of_the_desk() }));
    document["tests"]
        .as_array()
        .unwrap_or_else(|| panic!("no `tests`: {document:#}"))
        .clone()
}

/// The printed entry of the test that starts on the line.
fn entry_at(tests: &[Value], first_line: u64) -> &Value {
    tests
        .iter()
        .find(|test| test["first_line"] == first_line)
        .unwrap_or_else(|| panic!("no test at line {first_line}: {tests:#?}"))
}

// behavior-graph-builder-dotnet: `azimuth structure facts` lists under `tests` each test of the sample with its unit, its file and its first and last line
#[test]
fn facts_json_lists_each_test_with_its_area() {
    let tests = printed_tests();
    assert_eq!(tests.len(), 2, "{tests:#?}");
    let test = entry_at(&tests, 4);
    assert_eq!(test["area"], "all", "{test:#}");
    assert_eq!(test["unit"], "LendTests", "{test:#}");
    assert_eq!(test["file"], "desk/LendTests.txt", "{test:#}");
    assert_eq!(test["last_line"], 9, "{test:#}");
}

// behavior-graph-builder-dotnet: `azimuth structure facts` lists under `tests` each test of the sample with its unit, its file and its first and last line
#[test]
fn facts_json_holds_an_empty_list_of_tests() {
    let document = printed(json!({}));
    assert_eq!(document["tests"], json!([]), "{document:#}");
}

// behavior-graph-builder-dotnet: `azimuth structure facts` lists under `tests` each test of the sample with its unit, its file and its first and last line
#[test]
fn facts_text_lists_each_test() {
    let text = text_of(json!({ "tests": tests_of_the_desk() }));
    for words in ["LendTests", "desk/LendTests.txt:4", "desk/LendTests.txt:11"] {
        assert!(text.contains(words), "no {words:?}:\n{text}");
    }
}

// behavior-graph-builder-dotnet: Two tests of one test class that call different members have different `references` in their entries of `tests`
#[test]
fn facts_json_keeps_the_references_of_each_test() {
    let tests = printed_tests();
    assert_eq!(
        entry_at(&tests, 4)["references"],
        tests_of_the_desk()[0]["references"],
        "{tests:#?}"
    );
}

// behavior-graph-builder-dotnet: A reference of a test into another area carries `to_file` and `to_line` in its entry of `tests`
#[test]
fn facts_json_keeps_the_place_of_a_reference_of_a_test() {
    let tests = printed_tests();
    assert_eq!(
        entry_at(&tests, 11)["references"],
        tests_of_the_desk()[1]["references"],
        "{tests:#?}"
    );
}

// behavior-graph-builder-dotnet: With `follow`, a reference that stands in a property of the context names that property under `in_property`
#[test]
fn facts_json_keeps_the_property_of_a_reference() {
    let document = printed(json!({ "references": [
        { "from": "Loans/Lend", "to": "LoanCard", "in_property": "Cards", "file": "desk/Lend.txt", "line": 6 },
        { "from": "Loans/Lend", "to": "Money", "file": "desk/Lend.txt", "line": 4 }
    ] }));
    let references = document["references"].as_array().unwrap();
    let to = |unit: &str| {
        references
            .iter()
            .find(|reference| reference["to"] == unit)
            .unwrap()
    };
    assert_eq!(to("LoanCard")["in_property"], "Cards", "{document:#}");
    assert_eq!(to("Money").get("in_property"), None, "{document:#}");
}

// behavior-graph-builder-dotnet: An implementation of an interface outside the repository that a kind's `discovered_through` names is listed with `interface_type` and no `interface`
#[test]
fn facts_text_names_an_outside_interface_by_its_type_alone() {
    let text = text_of(json!({ "implementations": [
        { "unit": "Loans/Reminder", "interface_type": "Desk.IStartTask", "members": ["Start"],
          "file": "desk/Reminder.txt", "line": 2 }
    ] }));
    let line = text
        .lines()
        .find(|line| line.contains("Loans/Reminder"))
        .unwrap_or_else(|| panic!("{text}"));
    assert!(
        line.contains("Desk.IStartTask") && !line.contains("null"),
        "{line}"
    );
}

fn calls_of_the_desk() -> Value {
    json!({
        "needs": [
            { "unit": "Loans/Lend", "kind": "route", "address": "desk: GET /loans", "finder": "desk-client",
              "file": "desk/Lend.txt", "line": 4 }
        ],
        "unread": [
            { "unit": "Loans/Lend", "finder": "desk-client", "file": "desk/Lend.txt", "line": 7,
              "reason": "the route is no text the builder can read" },
            { "unit": "Loans/Reminder", "file": "desk/Reminder.txt", "line": 2,
              "reason": "the address of the offer is computed" }
        ]
    })
}

fn printed_unread() -> Vec<Value> {
    let document = printed(calls_of_the_desk());
    document["unread"]
        .as_array()
        .unwrap_or_else(|| panic!("no `unread`: {document:#}"))
        .clone()
}

// behavior-graph-builder-dotnet: `azimuth structure facts` prints each call that the builder could not read, with the reason
#[test]
fn facts_json_lists_each_unread_call_with_its_area_and_reason() {
    let unread = printed_unread();
    assert_eq!(unread.len(), 2, "{unread:#?}");
    let call = unread
        .iter()
        .find(|call| call["line"] == 7)
        .unwrap_or_else(|| panic!("{unread:#?}"));
    assert_eq!(call["area"], "all", "{call:#}");
    assert_eq!(call["unit"], "Loans/Lend", "{call:#}");
    assert_eq!(call["finder"], "desk-client", "{call:#}");
    assert_eq!(call["file"], "desk/Lend.txt", "{call:#}");
    assert_eq!(
        call["reason"], "the route is no text the builder can read",
        "{call:#}"
    );
    let other = unread.iter().find(|call| call["line"] == 2).unwrap();
    assert_eq!(other.get("finder"), None, "{other:#}");
}

// behavior-graph-builder-dotnet: `azimuth structure facts` prints each call that the builder could not read, with the reason
#[test]
fn facts_json_holds_an_empty_list_of_unread_calls() {
    let document = printed(json!({}));
    assert_eq!(document["unread"], json!([]), "{document:#}");
}

// behavior-graph-builder-dotnet: `azimuth structure facts` prints each call that the builder could not read, with the reason
#[test]
fn facts_text_lists_each_unread_call_with_its_reason() {
    let text = text_of(calls_of_the_desk());
    for words in [
        "desk/Lend.txt:7",
        "the route is no text the builder can read",
        "desk/Reminder.txt:2",
    ] {
        assert!(text.contains(words), "no {words:?}:\n{text}");
    }
}

// behavior-graph-builder-dotnet: A need names under `finder` the `[[need]]` entry that picked out its call
#[test]
fn facts_json_keeps_the_finder_of_a_need() {
    let document = printed(calls_of_the_desk());
    assert_eq!(
        document["needs"][0]["finder"], "desk-client",
        "{document:#}"
    );
}
