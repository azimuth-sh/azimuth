//! The behaviors of step 15 of docs/increments/alpha-14-structure.md on `azimuth structure facts`.
//! The builder is `test-graph-builder`, which prints the document a test wrote.

use azimuth_tests::*;

const FACTS: [&str; 2] = ["structure", "facts"];

fn references() -> serde_json::Value {
    json!([
        { "from": "Api/Routes", "to": "Loans/Lend", "member": "Handle", "registers": true, "file": "desk/Routes.txt", "line": 11 },
        { "from": "Loans/Lend", "to": "Money", "member": "Round", "file": "desk/Lend.txt", "line": 4 },
        { "from": "Loans/Lend", "to": "LoanCard", "file": "desk/Lend.txt", "line": 6 }
    ])
}

fn implementations() -> serde_json::Value {
    json!([
        { "unit": "Rules/LimitRule", "interface": "Rules/Contract", "interface_type": "Desk.ILoanRule",
          "members": ["Check", "Describe"], "file": "desk/LimitRule.txt", "line": 3 }
    ])
}

fn needs() -> serde_json::Value {
    json!([
        { "unit": "Loans/LendPage", "kind": "route", "address": "desk: GET /loans", "file": "desk/LendPage.txt", "line": 8 },
        { "unit": "Loans/LendPage", "kind": "grpc", "address": "desk: library.v1.Loans/Lend", "file": "desk/LendPage.txt", "line": 9 }
    ])
}

fn offers() -> serde_json::Value {
    json!([
        { "unit": "Loans/Lend", "kind": "route", "address": "POST /loans", "file": "desk/Routes.txt", "line": 11 },
        { "unit": "Loans/Lend", "kind": "grpc", "address": "library.v1.Loans/Return", "file": "desk/Lend.txt", "line": 2 }
    ])
}

fn fact_rows() -> serde_json::Value {
    json!({
        "http_call": [
            { "unit": "LendTests", "file": "desk/LendTests.txt", "line": 14,
              "columns": { "method": "GetAsync", "route": "/api/loans" } }
        ],
        "package": [
            { "file": "desk/Desk.csproj", "line": 7, "columns": { "project": "Desk", "package": "Dapper" } }
        ]
    })
}

fn unreadable() -> serde_json::Value {
    json!([{ "file": "desk/HalfWritten.txt", "reason": "the brace on line 3 is not closed" }])
}

fn facts_document() -> serde_json::Value {
    graph_document(json!({
        "references": references(),
        "implementations": implementations(),
        "needs": needs(),
        "offers": offers(),
        "facts": fact_rows(),
        "unreadable": unreadable()
    }))
}

fn text_of(repo: &Repo) -> String {
    let output = repo.azimuth(&FACTS);
    output.expect_status(0);
    output.stdout.clone()
}

fn facts_text() -> String {
    text_of(&Repo::desk_with_graph(&facts_document()))
}

fn printed() -> serde_json::Value {
    let repo = Repo::desk_with_graph(&facts_document());
    let output = repo.azimuth(&["structure", "facts", "--json"]);
    output.expect_status(0);
    output.json()
}

fn expect_words(text: &str, words: &[&str]) {
    for word in words {
        assert!(text.contains(word), "no {word:?}:\n{text}");
    }
}

/// The one line of the text that holds every word.
fn line_with<'a>(text: &'a str, words: &[&str]) -> &'a str {
    let lines: Vec<&str> = text.lines().filter(|line| words.iter().all(|word| line.contains(word))).collect();
    assert_eq!(lines.len(), 1, "{} lines hold {words:?}:\n{text}", lines.len());
    lines[0]
}

/// The list holds exactly the reported entries, each with the area.
fn expect_entries(document: &serde_json::Value, list: &str, reported: &serde_json::Value) {
    let printed = document[list].as_array().unwrap_or_else(|| panic!("no `{list}`: {document:#}"));
    let reported = reported.as_array().unwrap();
    assert_eq!(printed.len(), reported.len(), "{list}: {document:#}");
    for entry in reported {
        let mut expected = entry.clone();
        expected["area"] = json!("all");
        assert!(printed.contains(&expected), "no {expected:#} in {document:#}");
    }
}

/// The offers as they are printed, with the component in front of each address.
fn offers_with_component(component: &str) -> serde_json::Value {
    let mut entries = offers();
    for entry in entries.as_array_mut().unwrap() {
        entry["address"] = json!(format!("{component}: {}", entry["address"].as_str().unwrap()));
    }
    entries
}

// The text

// behavior-alpha-14-structure: `azimuth structure facts` prints the facts that the builder reports
#[test]
fn facts_prints_what_the_builder_reports() {
    expect_words(&facts_text(), &["Api/Routes", "Rules/LimitRule", "desk: GET /loans", "desk: POST /loans", "http_call", "desk/HalfWritten.txt"]);
}

// behavior-alpha-14-structure: `azimuth structure facts` prints the references between units, each with the member used
#[test]
fn facts_prints_references_with_their_members() {
    let text = facts_text();
    line_with(&text, &["Api/Routes", "Loans/Lend", "Handle"]);
    line_with(&text, &["Loans/Lend", "Money", "Round"]);
    line_with(&text, &["Loans/Lend", "LoanCard"]);
}

// behavior-alpha-14-structure: `azimuth structure facts` shows which references register an offer
#[test]
fn facts_shows_the_registering_references() {
    let text = facts_text();
    assert!(line_with(&text, &["Api/Routes", "Loans/Lend"]).contains("regist"), "{text}");
    assert!(!line_with(&text, &["Loans/Lend", "Money"]).contains("regist"), "{text}");
}

// behavior-alpha-14-structure: `azimuth structure facts` prints the implementations of interfaces, each with its members
#[test]
fn facts_prints_implementations_with_their_members() {
    let text = facts_text();
    expect_words(&text, &["Rules/LimitRule", "Check", "Describe"]);
    assert!(text.contains("Rules/Contract") || text.contains("Desk.ILoanRule"), "the interface is not named:\n{text}");
}

// behavior-alpha-14-structure: `azimuth structure facts` prints the needs and offers of units, each with its link `kind`
#[test]
fn facts_prints_needs_and_offers_with_their_kind() {
    let text = facts_text();
    for (address, kind) in [
        ("desk: GET /loans", "route"),
        ("desk: library.v1.Loans/Lend", "grpc"),
        ("desk: POST /loans", "route"),
        ("desk: library.v1.Loans/Return", "grpc"),
    ] {
        assert!(line_with(&text, &[address]).contains(kind), "{address} has no kind {kind}:\n{text}");
    }
}

// behavior-alpha-14-structure: `azimuth structure facts` prints the rows of each declared fact
#[test]
fn facts_prints_the_rows_of_each_fact() {
    let text = facts_text();
    expect_words(&text, &["http_call", "desk/LendTests.txt", "GetAsync", "/api/loans", "Dapper", "desk/Desk.csproj"]);
}

// behavior-alpha-14-structure: `azimuth structure facts` prints each file that the builder could not read, with the reason
#[test]
fn facts_prints_the_unreadable_files() {
    expect_words(&facts_text(), &["desk/HalfWritten.txt", "the brace on line 3 is not closed"]);
}

// The document

// behavior-alpha-14-structure: `azimuth structure facts --json` prints a `structure-facts-1` document
#[test]
fn facts_json_is_a_structure_facts_document() {
    let document = printed();
    assert_eq!(document["format"], "structure-facts-1", "{document:#}");
    assert_no_null(&document, "structure facts");
}

// behavior-alpha-14-structure: Each entry of `references` in `structure-facts-1` holds `area`, `from`, `to`, `member`, `file` and `line`
#[test]
fn each_printed_reference_holds_its_fields() {
    expect_entries(&printed(), "references", &references());
}

// behavior-alpha-14-structure: An entry of `references` in `structure-facts-1` holds `registers` as `true` for a registering reference, and no `registers` otherwise
#[test]
fn only_a_registering_reference_holds_registers() {
    let document = printed();
    let entries = document["references"].as_array().unwrap();
    assert_eq!(entries.len(), 3, "{document:#}");
    for entry in entries {
        match entry["from"].as_str().unwrap() {
            "Api/Routes" => assert_eq!(entry.get("registers"), Some(&json!(true)), "{entry:#}"),
            _ => assert_eq!(entry.get("registers"), None, "{entry:#}"),
        }
    }
}

// behavior-alpha-14-structure: Each entry of `implementations` in `structure-facts-1` holds `area`, `unit`, `interface`, `interface_type`, `members`, `file` and `line`
#[test]
fn each_printed_implementation_holds_its_fields() {
    expect_entries(&printed(), "implementations", &implementations());
}

// behavior-alpha-14-structure: Each entry of `needs` and of `offers` in `structure-facts-1` holds `area`, `unit`, `kind`, `address`, `file` and `line`
#[test]
fn each_printed_need_and_offer_holds_its_fields() {
    let document = printed();
    expect_entries(&document, "needs", &needs());
    expect_entries(&document, "offers", &offers_with_component("desk"));
}

// behavior-alpha-14-structure: A printed need and a printed offer carry the component in front of the address
#[test]
fn printed_addresses_carry_their_component() {
    let area = |need: &str, offer: &str| {
        graph_document(json!({
            "needs": [{ "unit": "U", "kind": "route", "address": need, "file": "f.txt", "line": 1 }],
            "offers": [{ "unit": "U", "kind": "route", "address": offer, "file": "f.txt", "line": 2 }]
        }))
    };
    let repo = Repo::two_areas_with_graphs(
        &area("website: GET /health", "GET /api/payouts"),
        &area("api: GET /api/payouts", "GET /payouts"),
    );
    let output = repo.azimuth(&["structure", "facts", "--json"]);
    output.expect_status(0);
    let document = output.json();
    let addresses = |list: &str| {
        let mut found: Vec<(String, String)> = document[list]
            .as_array()
            .unwrap_or_else(|| panic!("no `{list}`: {document:#}"))
            .iter()
            .map(|entry| (entry["area"].as_str().unwrap().to_string(), entry["address"].as_str().unwrap().to_string()))
            .collect();
        found.sort();
        found
    };
    let pairs = |pairs: [(&str, &str); 2]| pairs.map(|(area, address)| (area.to_string(), address.to_string())).to_vec();
    assert_eq!(addresses("needs"), pairs([("api", "website: GET /health"), ("website", "api: GET /api/payouts")]));
    assert_eq!(addresses("offers"), pairs([("api", "api: GET /api/payouts"), ("website", "website: GET /payouts")]));
}

// behavior-alpha-14-structure: `structure-facts-1` holds under `facts` each fact name with its rows, each with `area`, `file`, `line` and `columns`
#[test]
fn printed_facts_hold_their_rows() {
    let document = printed();
    for (name, rows) in fact_rows().as_object().unwrap() {
        expect_entries(&document["facts"], name, rows);
    }
}

// behavior-alpha-14-structure: Each entry of `unreadable` in `structure-facts-1` holds `area`, `file` and `reason`
#[test]
fn each_printed_unreadable_file_holds_its_fields() {
    expect_entries(&printed(), "unreadable", &unreadable());
}
