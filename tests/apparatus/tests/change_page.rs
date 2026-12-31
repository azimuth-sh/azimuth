//! The behaviors of step 11 of docs/increments/alpha-14-mechanisms.md: `azimuth change page`
//! writes one static HTML page of the change in progress. The sample's library desk starts to
//! let its staff hold a sixth loan; the code repository case uses the payouts workspace.
//!
//! The page is read as a reader sees it: tags are dropped and entities decoded. A Requirement's
//! part of the page starts at the heading that holds its id and ends at the next heading that holds
//! the id of another Requirement. Folded content is what a closed `<details>` hides.
//!
//! No test can open a browser: every run has stand-ins for `open` and `xdg-open` first on its
//! PATH, or a PATH with neither.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use azimuth_tests::*;

const PAGE: &str = ".azimuth/pages/change.html";

const STAFF: &str = "staff-may-hold-a-sixth-loan";
const STAFF_STATEMENT: &str = "A borrower recorded as staff holds at most six loans.";
const STAFF_SCENARIO: &str = "staff-member-asks-for-another-book";
const STAFF_SCENARIO_TEXT: &str = "A member of staff who holds five loans asks for one more book.";
const STAFF_CHECK: &str = "desk-lends-a-sixth-book-to-staff";
const STAFF_CLAIM: &str = "The desk lends a further book to a borrower recorded as staff.";
const STAFF_CHOICE: &str = "staff are recognised at the desk and not by a nightly job";

const LENDING_REALIZATION: &str = "azimuth/capabilities/lending/realization.md";

const PROPOSAL: &str = "The town asked the desk to lend its staff one book more.";
const SECOND_PROPOSAL: &str = "Fines are to be collected at the desk in coins.";

const LIMIT_STATEMENT: &str = "A borrower holds at most five loans at a time.";

/// The name of the program that opens a page on this system, and the name of the other system's.
fn openers() -> (&'static str, &'static str) {
    if cfg!(target_os = "macos") {
        ("open", "xdg-open")
    } else {
        ("xdg-open", "open")
    }
}

/// A PATH whose first folder holds a stand-in for both openers. Each records its arguments in a
/// log of its own name and ends with `status`.
fn path_with_stand_ins(repo: &Repo, status: i32) -> String {
    let folder = repo.beside(&format!("openers-{status}"));
    std::fs::create_dir_all(&folder).unwrap();
    for name in [openers().0, openers().1] {
        let script = folder.join(name);
        let log = repo.beside(&format!("{name}.log"));
        std::fs::write(&script, format!("#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{}'\nexit {status}\n", log.display())).unwrap();
        set_mode(&script, 0o755);
    }
    format!("{}:{}", folder.display(), repo.path_without_programs(&[]))
}

/// What the stand-in of this name was called with. A command need not wait for the opener, so a
/// caller that expects a call waits for it.
fn opened(repo: &Repo, name: &str, expected: bool) -> Vec<String> {
    let log = repo.beside(&format!("{name}.log"));
    let limit = Instant::now() + Duration::from_secs(if expected { 10 } else { 0 });
    loop {
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        if !text.is_empty() || Instant::now() >= limit {
            return text.lines().map(str::to_string).collect();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn change_page(repo: &Repo, args: &[&str]) -> Output {
    let path = path_with_stand_ins(repo, 0);
    let mut all = vec!["change", "page"];
    all.extend_from_slice(args);
    repo.azimuth_with_env(&all, &[("PATH", &path)])
}

/// Runs the command, which must succeed, and returns the page it wrote.
#[track_caller]
fn page(repo: &Repo, args: &[&str]) -> Page {
    change_page(repo, args).expect_status(0);
    written(repo)
}

#[track_caller]
fn written(repo: &Repo) -> Page {
    let file = repo.path(PAGE);
    let html = std::fs::read_to_string(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display()));
    Page::new(&html)
}

/// The page without what a reader never sees: its head, styles, scripts and comments.
struct Page {
    body: String,
}

fn without_elements(html: &str, open: &str, close: &str) -> String {
    let mut text = html.to_string();
    while let Some(start) = text.find(open) {
        let end = text[start..].find(close).map_or(text.len(), |end| start + end + close.len());
        text.replace_range(start..end, " ");
    }
    text
}

fn seen(html: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => {
                in_tag = false;
                text.push(' ');
            }
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    let text = text
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The start of each heading element, with the words it shows.
fn headings(html: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for level in 1..=6 {
        let close = format!("</h{level}>");
        for (start, _) in html.match_indices(&format!("<h{level}")) {
            let end = html[start..].find(&close).map_or(html.len(), |end| start + end);
            found.push((start, seen(&html[start..end])));
        }
    }
    found.sort();
    found
}

/// Whether the words hold the id as a whole word, so that an id is not found inside a longer one.
fn names(words: &str, id: &str) -> bool {
    words.split(|c: char| !(c.is_alphanumeric() || c == '-')).any(|word| word == id)
}

impl Page {
    fn new(html: &str) -> Page {
        let mut body = without_elements(html, "<!--", "-->");
        for (open, close) in [("<head>", "</head>"), ("<style", "</style>"), ("<script", "</script>")] {
            body = without_elements(&body, open, close);
        }
        Page { body }
    }

    fn text(&self) -> String {
        seen(&self.body)
    }

    #[track_caller]
    fn heading_of(&self, id: &str) -> usize {
        headings(&self.body)
            .into_iter()
            .find(|(_, words)| names(words, id))
            .map(|(start, _)| start)
            .unwrap_or_else(|| panic!("no heading holds {id}:\n{}", self.body))
    }

    /// The part of the page of the Requirement `id`, where `others` are the other Requirements.
    #[track_caller]
    fn part(&self, id: &str, others: &[&str]) -> Page {
        let start = self.heading_of(id);
        let end = headings(&self.body)
            .into_iter()
            .find(|(at, words)| *at > start && others.iter().any(|other| names(words, other)))
            .map_or(self.body.len(), |(at, _)| at);
        Page { body: self.body[start..end].to_string() }
    }

    /// What a reader sees before anything is unfolded: each closed `<details>` shows its summary.
    fn unfolded(&self) -> String {
        let mut shown = String::new();
        let mut rest = self.body.as_str();
        while let Some(start) = rest.find("<details") {
            shown.push_str(&rest[..start]);
            let mut depth = 0;
            let mut at = start;
            loop {
                let inner = rest[at + 1..].find("<details").map(|next| at + 1 + next);
                let close = rest[at + 1..].find("</details>").map(|next| at + 1 + next);
                match (inner, close) {
                    (Some(inner), Some(close)) if inner < close => {
                        depth += 1;
                        at = inner;
                    }
                    (_, Some(close)) if depth > 0 => {
                        depth -= 1;
                        at = close;
                    }
                    (_, Some(close)) => {
                        at = close + "</details>".len();
                        break;
                    }
                    (_, None) => {
                        at = rest.len();
                        break;
                    }
                }
            }
            let element = &rest[start..at];
            let tag = &element[..element.find('>').unwrap_or(element.len())];
            if tag.split_whitespace().any(|word| word == "open" || word.starts_with("open=")) {
                shown.push_str(element);
            } else if let (Some(from), Some(to)) = (element.find("<summary"), element.find("</summary>")) {
                shown.push_str(&element[from..to + "</summary>".len()]);
            }
            rest = &rest[at..];
        }
        shown.push_str(rest);
        seen(&shown)
    }

    fn marked_not_committed(&self) -> bool {
        self.text().to_lowercase().contains("not committed")
    }
}

fn on_branch(repo: &Repo) {
    repo.git(&["checkout", "--quiet", "-b", "change"]);
}

fn branch() -> Repo {
    let repo = Repo::sample();
    on_branch(&repo);
    repo
}

/// The new Requirement with its Scenario, its Check, its entry in `realization.md` and its test.
fn add_staff(repo: &Repo) {
    repo.append(
        LENDING_SPEC,
        &format!("\n### Requirement: {STAFF}\n{STAFF_STATEMENT}\nReason: the desk treats every borrower alike.\n\n#### Scenario: {STAFF_SCENARIO}\n{STAFF_SCENARIO_TEXT}\n"),
    );
    repo.append(
        LENDING_VERIFICATION,
        &format!("\n### Requirement: {STAFF}\n#### Scenario: {STAFF_SCENARIO}\n- Check: {STAFF_CHECK}\n  Suite: desk-checks\n  {STAFF_CLAIM}\n"),
    );
    repo.write(
        LENDING_REALIZATION,
        &format!("### Requirement: {STAFF}\nUnit: file desk/lending.txt, in all\n- Choice: {STAFF_CHOICE}.\n  A nightly job would answer a day late.\n"),
    );
    repo.write("suites/desk-checks/staff.test", &format!("test: {STAFF_CHECK}\n# Check: {STAFF_CHECK}\noutcome: passed\n"));
}

fn add_proposal(repo: &Repo, name: &str, words: &str) {
    repo.write(&format!("azimuth/changes/{name}/proposal.md"), &format!("# Proposal\n\n{words}\n"));
}

/// The sample on a branch that commits the new Requirement and the proposal of `staff-loans`.
fn staff_change() -> Repo {
    let repo = branch();
    add_proposal(&repo, "staff-loans", PROPOSAL);
    add_staff(&repo);
    repo.commit_all("the staff may hold a sixth loan");
    repo
}

fn changed_requirements(repo: &Repo) -> Vec<String> {
    let output = repo.azimuth(&["change", "diff", "--json"]);
    output.expect_status(0);
    let document = output.json();
    let mut ids = strings_of(&document["requirements"]["added"]);
    ids.extend(strings_of(&document["requirements"]["changed"]));
    ids
}

// The page and its path

// behavior-alpha-14-mechanisms: `azimuth change page` writes one static HTML page of the change in progress from the working tree
#[test]
fn one_static_page_holds_the_change_of_the_working_tree() {
    let repo = branch();
    add_proposal(&repo, "staff-loans", PROPOSAL);
    add_staff(&repo);
    let text = page(&repo, &[]).text();
    for words in [PROPOSAL, STAFF, STAFF_STATEMENT, STAFF_CHECK] {
        assert!(text.contains(words), "the page does not hold {words:?}:\n{text}");
    }
    let pages = files_under(&repo.path(".azimuth/pages"));
    assert_eq!(pages.len(), 1, "{pages:?}");
    let html = std::fs::read_to_string(repo.path(PAGE)).unwrap().to_lowercase();
    assert!(html.contains("<html"), "{html}");
    for loaded in ["src=\"http", "src=\"//", "<link rel=\"stylesheet\" href=\"http"] {
        assert!(!html.contains(loaded), "the page loads {loaded}:\n{html}");
    }
}

// behavior-alpha-14-mechanisms: The page is written to `.azimuth/pages/change.html` in the worktree
#[test]
fn the_page_is_written_in_the_worktree_of_the_change() {
    let repo = Repo::sample();
    let worktree = repo.worktree_beside("staff-loans", "staff-loans");
    add_proposal(&worktree, "staff-loans", PROPOSAL);
    let path = path_with_stand_ins(&worktree, 0);
    worktree.azimuth_in(&worktree.path("desk"), &["change", "page"], &[("PATH", &path)]).expect_status(0);
    assert!(written(&worktree).text().contains(PROPOSAL));
    assert!(!repo.path(PAGE).exists(), "the page is in the main checkout");
    assert!(!worktree.path("desk").join(PAGE).exists(), "the page is under the folder the command ran in");
}

// behavior-alpha-14-mechanisms: A second run writes the page again with the content of the tree at that run
#[test]
fn a_second_run_writes_the_tree_of_that_run() {
    let repo = branch();
    repo.replace(LENDING_SPEC, LIMIT_STATEMENT, "A borrower holds at most eight loans at a time.");
    assert!(page(&repo, &[]).text().contains("at most eight loans"));
    repo.replace(LENDING_SPEC, "at most eight loans", "at most nine loans");
    let text = page(&repo, &[]).text();
    assert!(text.contains("at most nine loans"), "{text}");
    assert!(!text.contains("at most eight loans"), "{text}");
}

// behavior-alpha-14-mechanisms: `azimuth change page` prints the path of the page
#[test]
fn the_command_prints_the_path_of_the_page() {
    let repo = staff_change();
    let output = change_page(&repo, &[]);
    output.expect_status(0);
    assert!(output.text().contains(PAGE), "{}", output.text());
    assert!(repo.path(PAGE).is_file());
    for name in [openers().0, openers().1] {
        assert!(opened(&repo, name, false).is_empty(), "`{name}` was called without `--open`");
    }
}

// behavior-alpha-14-mechanisms: The page does not show in `git status`
#[test]
fn the_page_does_not_show_in_git_status() {
    let repo = staff_change();
    // A fresh clone or a new worktree has no `.azimuth/` yet.
    std::fs::remove_dir_all(repo.path(".azimuth")).unwrap();
    let before = repo.git(&["status", "--porcelain", "--untracked-files=all"]);
    change_page(&repo, &[]).expect_status(0);
    assert!(repo.path(PAGE).is_file());
    assert_eq!(repo.git(&["status", "--porcelain", "--untracked-files=all"]), before);
}

// What the page shows

// behavior-alpha-14-mechanisms: The page shows the proposal before the Requirements
#[test]
fn the_proposal_stands_before_the_requirements() {
    let repo = staff_change();
    repo.replace(LENDING_SPEC, LIMIT_STATEMENT, "A borrower who is not staff holds at most five loans at a time.");
    let page = page(&repo, &[]);
    let proposal = page.body.find(PROPOSAL).unwrap_or_else(|| panic!("no proposal:\n{}", page.body));
    for id in [LOAN_LIMIT, STAFF] {
        assert!(proposal < page.heading_of(id), "{id} stands before the proposal:\n{}", page.body);
    }
}

// behavior-alpha-14-mechanisms: The page shows each Requirement that the change adds or changes, with its Scenarios
#[test]
fn every_added_and_changed_requirement_is_shown_with_its_scenarios() {
    let repo = staff_change();
    repo.replace(LENDING_SPEC, LIMIT_STATEMENT, "A borrower who is not staff holds at most five loans at a time.");
    let changed = changed_requirements(&repo);
    assert!(changed.contains(&STAFF.to_string()) && changed.contains(&LOAN_LIMIT.to_string()), "{changed:?}");
    let page = page(&repo, &[]);
    let limit = page.part(LOAN_LIMIT, &[STAFF]).text();
    for words in [SIXTH_LOAN, "The desk refuses the loan and the borrower keeps five.", RETURNED_BOOK, "The desk lends it."] {
        assert!(limit.contains(words), "the changed Requirement lacks {words:?}:\n{limit}");
    }
    let staff = page.part(STAFF, &[LOAN_LIMIT]).text();
    for words in [STAFF_SCENARIO, STAFF_SCENARIO_TEXT] {
        assert!(staff.contains(words), "the added Requirement lacks {words:?}:\n{staff}");
    }
    let text = page.text();
    assert!(!text.contains(LATE_FINE), "a Requirement the change left alone is shown:\n{text}");
}

// behavior-alpha-14-mechanisms: The page shows each Requirement that the change adds or changes, with its Scenarios
// behavior-alpha-14-mechanisms: Content that is not committed yet is marked as not committed
#[test]
fn an_edited_scenario_that_is_not_committed_shows_its_requirement_marked() {
    let repo = branch();
    repo.replace(LENDING_SPEC, "The desk lends it.", "The desk lends it at once.");
    let page = page(&repo, &[]);
    let part = page.part(LOAN_LIMIT, &[]);
    assert!(part.text().contains("The desk lends it at once."), "{}", part.text());
    assert!(part.marked_not_committed(), "{}", part.text());
}

// behavior-alpha-14-mechanisms: The page shows under each such Requirement its entry in `realization.md`
#[test]
fn each_requirement_has_its_own_entry_under_it() {
    let repo = staff_change();
    repo.replace(LENDING_SPEC, LIMIT_STATEMENT, "A borrower who is not staff holds at most five loans at a time.");
    repo.append(
        LENDING_REALIZATION,
        &format!("\n### Requirement: {LOAN_LIMIT}\nUnit: folder desk, in all\n- Choice: a loan is counted when the book is handed over.\n  A count taken later could miss a loan.\n"),
    );
    let page = page(&repo, &[]);
    let staff = page.part(STAFF, &[LOAN_LIMIT]).text();
    let limit = page.part(LOAN_LIMIT, &[STAFF]).text();
    assert!(staff.contains("desk/lending.txt") && staff.contains(STAFF_CHOICE), "{staff}");
    assert!(!staff.contains("handed over"), "{staff}");
    assert!(limit.contains("counted when the book is handed over"), "{limit}");
    assert!(!limit.contains(STAFF_CHOICE), "{limit}");
}

// behavior-alpha-14-mechanisms: The page shows under each such Requirement its Checks
#[test]
fn each_requirement_has_its_own_checks_under_it() {
    let repo = staff_change();
    repo.replace(LENDING_SPEC, LIMIT_STATEMENT, "A borrower who is not staff holds at most five loans at a time.");
    let page = page(&repo, &[]);
    let staff = page.part(STAFF, &[LOAN_LIMIT]).text();
    let limit = page.part(LOAN_LIMIT, &[STAFF]).text();
    assert!(staff.contains(STAFF_CHECK) && staff.contains(STAFF_CLAIM), "{staff}");
    assert!(!staff.contains("The desk refuses a sixth loan"), "{staff}");
    for words in ["The desk refuses a sixth loan to a borrower who holds five.", "After one return the desk lends again"] {
        assert!(limit.contains(words), "{words:?}:\n{limit}");
    }
    assert!(!limit.contains(STAFF_CHECK), "{limit}");
}

// behavior-alpha-14-mechanisms: The full text of each Requirement is folded under it on the page
#[test]
fn the_statement_of_a_requirement_is_folded_under_it() {
    let repo = staff_change();
    let part = page(&repo, &[]).part(STAFF, &[]);
    assert!(part.text().contains(STAFF_STATEMENT), "{}", part.body);
    let unfolded = part.unfolded();
    assert!(names(&unfolded, STAFF), "the id is folded away:\n{}", part.body);
    assert!(!unfolded.contains(STAFF_STATEMENT), "the statement is not folded:\n{}", part.body);
}

const PATTERN_INTENT: &str = "azimuth/patterns/limits/rate-limiting/intent.md";
const PATTERN_STATEMENT: &str = "A request beyond the share of its sender is refused.";
const ADDED_SENTENCE: &str = "A refused request is never counted a second time.";
const USES: [&str; 2] = ["loans-are-rate-limited", "returns-are-rate-limited"];

/// The sample with the pattern `rate-limiting` on `main`, used by the given number of
/// Requirements, and then edited on a branch.
fn edited_pattern(uses: usize) -> Repo {
    let repo = Repo::sample();
    repo.write(
        PATTERN_INTENT,
        &format!("### Requirement: requests-are-limited\n{PATTERN_STATEMENT}\nReason: one sender must not slow every other sender.\n\n#### Scenario: request-over-the-share-is-refused\nA sender asks once too often. The request is refused.\n"),
    );
    for (id, capability) in USES.iter().zip(["limits/loans", "limits/returns"]).take(uses) {
        repo.write(&format!("azimuth/capabilities/{capability}/intent.md"), &format!("### Requirement: {id}\nPattern: rate-limiting\n"));
    }
    repo.commit_all("the pattern and its uses");
    on_branch(&repo);
    repo.replace(PATTERN_INTENT, PATTERN_STATEMENT, &format!("{PATTERN_STATEMENT} {ADDED_SENTENCE}"));
    repo.commit_all("the pattern says more");
    let output = repo.azimuth(&["change", "diff", "--json"]);
    output.expect_status(0);
    assert_eq!(strings_of(&output.json()["patterns"]["changed"]), vec!["rate-limiting"]);
    repo
}

// behavior-alpha-14-mechanisms: A pattern that the change edits appears once on the page, however many uses it has
#[test]
fn a_changed_pattern_appears_once_whatever_its_uses() {
    for uses in [0, 1, 2] {
        let page = page(&edited_pattern(uses), &[]);
        let named: Vec<String> = headings(&page.body).into_iter().map(|(_, words)| words).filter(|words| names(words, "rate-limiting")).collect();
        assert_eq!(named.len(), 1, "with {uses} uses:\n{}", page.body);
        assert!(page.text().contains(ADDED_SENTENCE), "with {uses} uses:\n{}", page.body);
        let unfolded = page.unfolded();
        assert!(unfolded.matches(ADDED_SENTENCE).count() <= 1, "with {uses} uses:\n{}", page.body);
    }
}

// behavior-alpha-14-mechanisms: The full text of each Requirement is folded under it on the page
#[test]
fn the_text_of_each_use_of_a_changed_pattern_is_folded() {
    let page = page(&edited_pattern(2), &[]);
    for id in USES {
        assert!(names(&page.text(), id), "the use {id} is not on the page:\n{}", page.body);
    }
    // Once unfolded for the pattern itself at most; the two uses keep their copies folded.
    assert!(page.unfolded().matches(ADDED_SENTENCE).count() <= 1, "{}", page.body);
    assert!(page.text().matches(ADDED_SENTENCE).count() >= 2, "no full text of a use:\n{}", page.body);
}

// Not committed

// behavior-alpha-14-mechanisms: Content that is not committed yet is marked as not committed
#[test]
fn a_committed_change_carries_no_mark() {
    let repo = staff_change();
    let page = page(&repo, &[]);
    assert!(page.text().contains(STAFF), "{}", page.body);
    assert!(!page.marked_not_committed(), "{}", page.body);
}

// behavior-alpha-14-mechanisms: Content that is not committed yet is marked as not committed
#[test]
fn only_the_requirement_that_is_not_committed_is_marked() {
    let repo = staff_change();
    // Staged counts as not committed too.
    repo.replace(RETURNS_SPEC, "### Requirement: late-return-owes-a-fine\n", "### Requirement: late-return-owes-a-fine\nStaff owe it too.\n");
    repo.git(&["add", "--all"]);
    let page = page(&repo, &[]);
    let staff = page.part(STAFF, &[LATE_FINE]);
    let fine = page.part(LATE_FINE, &[STAFF]);
    // The order of the two parts is free, so the mark is looked for in each alone.
    assert!(fine.marked_not_committed(), "{}", fine.body);
    assert!(!staff.marked_not_committed(), "{}", staff.body);
}

// behavior-alpha-14-mechanisms: Content that is not committed yet is marked as not committed
#[test]
fn a_new_requirement_a_check_an_entry_and_a_proposal_are_marked_until_committed() {
    let repo = branch();
    add_staff(&repo);
    let part = page(&repo, &[]).part(STAFF, &[]);
    assert!(part.marked_not_committed(), "a new Requirement:\n{}", part.body);

    repo.commit_all("the new Requirement");
    repo.replace(LENDING_VERIFICATION, STAFF_CLAIM, "The desk lends once more to a borrower recorded as staff.");
    let part = page(&repo, &[]).part(STAFF, &[]);
    assert!(part.marked_not_committed(), "an edited Check:\n{}", part.body);

    repo.commit_all("the Check");
    repo.replace(LENDING_REALIZATION, "a day late", "two days late");
    repo.replace(LENDING_REALIZATION, STAFF_CHOICE, "staff are recognised by their card");
    let part = page(&repo, &[]).part(STAFF, &[]);
    assert!(part.marked_not_committed(), "an edited entry:\n{}", part.body);

    repo.commit_all("the entry");
    add_proposal(&repo, "staff-loans", PROPOSAL);
    let whole = page(&repo, &[]);
    let before_requirements = Page { body: whole.body[..whole.heading_of(STAFF)].to_string() };
    assert!(before_requirements.text().contains(PROPOSAL), "{}", whole.body);
    assert!(before_requirements.marked_not_committed(), "a new proposal:\n{}", whole.body);
}

// Opening the page

// behavior-alpha-14-mechanisms: With `--open` the command opens the page with `open` on macOS and with `xdg-open` on Linux
#[test]
fn open_gives_the_page_to_the_opener_of_the_system() {
    let repo = staff_change();
    let output = change_page(&repo, &["--open"]);
    output.expect_status(0);
    assert!(output.text().contains(PAGE), "{}", output.text());
    let (opener, other) = openers();
    let arguments = opened(&repo, opener, true);
    assert_eq!(arguments.len(), 1, "`{opener}` was called with {arguments:?}");
    let given = arguments[0].strip_prefix("file://").unwrap_or(&arguments[0]);
    let given: PathBuf = repo.root().join(Path::new(given));
    assert_eq!(given.canonicalize().unwrap(), repo.path(PAGE).canonicalize().unwrap());
    assert!(opened(&repo, other, false).is_empty(), "`{other}` was called");
}

/// The command ran with `--open` and could not open the page.
#[track_caller]
fn expect_not_opened(repo: &Repo, path: &str) {
    let output = repo.azimuth_with_env(&["change", "page", "--open"], &[("PATH", path)]);
    output.expect_status(0);
    let text = output.text();
    assert!(text.contains(PAGE), "{text}");
    assert!(text.to_lowercase().contains("could not open"), "{text}");
    assert!(repo.path(PAGE).is_file());
}

// behavior-alpha-14-mechanisms: With `--open` and no browser to open, the command prints the path, says that it could not open the page and ends with status 0
#[test]
fn a_machine_with_no_opener_gets_the_path_and_status_zero() {
    let repo = staff_change();
    let path = repo.path_without_programs(&["open", "xdg-open"]);
    expect_not_opened(&repo, &path);
}

// behavior-alpha-14-mechanisms: With `--open` and no browser to open, the command prints the path, says that it could not open the page and ends with status 0
#[test]
fn an_opener_that_fails_gets_the_path_and_status_zero() {
    let repo = staff_change();
    let path = path_with_stand_ins(&repo, 3);
    expect_not_opened(&repo, &path);
}

// The proposal

// behavior-alpha-14-mechanisms: The proposal on the page is the one of the change folder that the branch adds under `azimuth/changes/`, compared with its target
// behavior-alpha-14-mechanisms: A change folder that the target already has gives the page no proposal
#[test]
fn only_the_folder_that_the_branch_adds_gives_the_proposal() {
    let repo = Repo::sample();
    add_proposal(&repo, "coin-fines", SECOND_PROPOSAL);
    repo.commit_all("a change that the target already has");
    on_branch(&repo);
    repo.append("azimuth/changes/coin-fines/proposal.md", "\nCoins only.\n");
    add_staff(&repo);
    let without = page(&repo, &[]).text();
    assert!(without.to_lowercase().contains("no proposal"), "{without}");
    assert!(!without.contains(SECOND_PROPOSAL), "{without}");

    add_proposal(&repo, "staff-loans", PROPOSAL);
    repo.commit_all("the change of this branch");
    let with = page(&repo, &[]).text();
    assert!(with.contains(PROPOSAL), "{with}");
    assert!(!with.contains(SECOND_PROPOSAL), "{with}");
    assert!(!with.to_lowercase().contains("no proposal"), "{with}");
}

// behavior-alpha-14-mechanisms: The page compares with the same base as `azimuth change diff`
#[test]
fn the_base_is_the_common_commit_with_the_fetched_target() {
    let repo = branch();
    add_proposal(&repo, "staff-loans", PROPOSAL);
    add_staff(&repo);
    repo.commit_all("the change");
    // The fetched target has moved on since the branch left it, and the local `main` already
    // holds the change, so neither its tip nor the local branch is the base.
    repo.git(&["checkout", "--quiet", "-b", "upstream", "main"]);
    repo.replace(RETURNS_SPEC, "### Requirement: late-return-owes-a-fine\n", "### Requirement: late-return-owes-a-fine\nThe fine is small.\n");
    repo.commit_all("the target moves on");
    repo.git(&["remote", "add", "origin", "../nowhere"]);
    repo.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    repo.git(&["checkout", "--quiet", "change"]);
    repo.git(&["branch", "--force", "main", "change"]);
    assert_eq!(changed_requirements(&repo), vec![STAFF]);
    let text = page(&repo, &[]).text();
    assert!(text.contains(PROPOSAL) && text.contains(STAFF), "{text}");
    assert!(!text.contains(LATE_FINE), "{text}");
}

// behavior-alpha-14-mechanisms: With no change folder that the branch adds, the page says "no proposal" and shows the rest
#[test]
fn a_fix_with_no_change_folder_shows_no_proposal_and_the_rest() {
    let repo = branch();
    add_staff(&repo);
    repo.commit_all("a fix under a grant");
    let page = page(&repo, &[]);
    assert!(page.text().to_lowercase().contains("no proposal"), "{}", page.body);
    let part = page.part(STAFF, &[]).text();
    for words in [STAFF_SCENARIO_TEXT, STAFF_CHOICE, STAFF_CLAIM] {
        assert!(part.contains(words), "{words:?}:\n{part}");
    }
}

fn two_change_folders() -> Repo {
    let repo = branch();
    add_proposal(&repo, "staff-loans", PROPOSAL);
    add_staff(&repo);
    repo.commit_all("one change");
    add_proposal(&repo, "coin-fines", SECOND_PROPOSAL);
    repo
}

// behavior-alpha-14-mechanisms: With several change folders that the branch adds, the command names them and ends with status 2
#[test]
fn several_change_folders_stop_the_command_and_are_named() {
    let repo = two_change_folders();
    let output = change_page(&repo, &["--open"]);
    output.expect_status(2);
    for name in ["staff-loans", "coin-fines"] {
        assert!(output.text().contains(name), "{name} is not named:\n{}", output.text());
    }
    assert!(!repo.path(PAGE).exists(), "a page was written");
    assert!(opened(&repo, openers().0, false).is_empty());
}

// behavior-alpha-14-mechanisms: `--change <name>` chooses one of several change folders
#[test]
fn change_chooses_one_of_several_folders() {
    let repo = two_change_folders();
    for (name, shown, other) in [("staff-loans", PROPOSAL, SECOND_PROPOSAL), ("coin-fines", SECOND_PROPOSAL, PROPOSAL)] {
        let text = page(&repo, &["--change", name]).text();
        assert!(text.contains(shown), "--change {name}:\n{text}");
        assert!(!text.contains(other), "--change {name}:\n{text}");
        assert!(text.contains(STAFF), "--change {name}:\n{text}");
    }
}

// behavior-alpha-14-mechanisms: In a code repository, the change folder is read from the model checkout that `.azimuth/checkouts.toml` names
#[test]
fn a_code_repository_reads_the_change_folder_of_the_named_model_checkout() {
    let workspace = Workspace::new();
    let model = workspace.model.worktree_beside("change/payouts", "cli-reversal");
    let cli = workspace.cli.worktree_beside("change/payouts-cli", "cli-reversal");
    cli.write(CHECKOUTS_FILE, "payouts = \"../payouts\"\n");
    add_proposal(&model, "cli-reversal", "The cli is to show a reversed payout.");
    model.commit_all("the proposal of the reversal");
    // The main clone of the model is not the checkout that the worktree names.
    add_proposal(&workspace.model, "api-paging", "The api is to list payouts in pages.");
    cli.append("cli/main.txt", "the command shows a reversal\n");
    let text = page(&cli, &[]).text();
    assert!(text.contains("The cli is to show a reversed payout."), "{text}");
    assert!(!text.contains("list payouts in pages"), "{text}");
    assert!(!model.path(PAGE).exists(), "the page is in the model checkout");
}

// The initiative whose map lists the change

const UNLISTED: &str = "no initiative's map lists this change";
const TAKES: &str = "the section on loans to staff";
const AFTER: &str = "loan-renewal";

/// The map of the initiative folder, a path under `azimuth/initiatives/`. A row is its first
/// cell, what it takes from the sources and what it comes after.
fn add_map(repo: &Repo, initiative: &str, rows: &[(&str, &str, &str)]) {
    let rows: String = rows.iter().map(|(change, takes, after)| format!("| {change} | {takes} | {after} |\n")).collect();
    repo.write(
        &format!("azimuth/initiatives/{initiative}/map.md"),
        &format!("# Map\n\n| Change | Takes from the sources | After |\n| --- | --- | --- |\n{rows}"),
    );
}

/// What a reader sees from the words of the proposal to the new Requirement, or to the end of a
/// page that does not show it.
#[track_caller]
fn under_proposal(page: &Page, proposal: &str) -> String {
    let start = page.body.find(proposal).unwrap_or_else(|| panic!("no {proposal:?}:\n{}", page.body));
    let end = headings(&page.body)
        .into_iter()
        .find(|(at, words)| *at > start && names(words, STAFF))
        .map_or(page.body.len(), |(at, _)| at);
    seen(&page.body[start..end])
}

// behavior-alpha-14-mechanisms: The page names, under the proposal, the initiative whose map lists the change, and shows that row
#[test]
fn the_initiative_and_its_row_stand_under_the_proposal() {
    let repo = staff_change();
    add_map(&repo, "partner-platform", &[("coin-fines", "the section on coins", ""), ("staff-loans", TAKES, AFTER)]);
    let part = under_proposal(&page(&repo, &[]), PROPOSAL);
    for words in ["partner-platform", TAKES, AFTER] {
        assert!(part.contains(words), "{words:?}:\n{part}");
    }
    assert!(!part.contains("the section on coins"), "{part}");
}

// behavior-alpha-14-mechanisms: A map under `azimuth/initiatives/finished/` that lists the change names its initiative on the page as well
#[test]
fn a_finished_map_names_its_initiative() {
    let repo = staff_change();
    add_map(&repo, "finished/2026-12-18-partner-onboarding", &[("staff-loans", TAKES, AFTER)]);
    let part = under_proposal(&page(&repo, &[]), PROPOSAL);
    for words in ["partner-onboarding", TAKES] {
        assert!(part.contains(words), "{words:?}:\n{part}");
    }
}

// behavior-alpha-14-mechanisms: The page names an open initiative by its bare name, such as `partner-platform`
#[test]
fn an_open_initiative_is_named_by_its_bare_name() {
    let repo = staff_change();
    add_map(&repo, "partner-platform", &[("staff-loans", TAKES, AFTER)]);
    let part = under_proposal(&page(&repo, &[]), PROPOSAL);
    assert!(names(&part, "partner-platform"), "{part}");
    for path in ["initiatives/partner-platform", "partner-platform/"] {
        assert!(!part.contains(path), "{path:?}:\n{part}");
    }
}

// behavior-alpha-14-mechanisms: The page names a finished initiative by its folder as it stands under `azimuth/initiatives/`, such as `finished/2026-12-18-partner-onboarding`
#[test]
fn a_finished_initiative_is_named_by_its_folder() {
    let repo = staff_change();
    add_map(&repo, "finished/2026-12-18-partner-onboarding", &[("staff-loans", TAKES, AFTER)]);
    let part = under_proposal(&page(&repo, &[]), PROPOSAL);
    assert!(part.contains("finished/2026-12-18-partner-onboarding"), "{part}");
    assert!(!part.contains("initiatives/finished"), "{part}");
}

// behavior-alpha-14-mechanisms: A row that the working tree adds to a map, not committed yet, names its initiative on the page
#[test]
fn a_row_that_is_not_committed_names_its_initiative() {
    let repo = staff_change();
    let other = ("coin-fines", "the section on coins", "");
    add_map(&repo, "partner-platform", &[other]);
    repo.commit_all("the map before the change");
    add_map(&repo, "partner-platform", &[other, ("staff-loans", TAKES, AFTER)]);
    let part = under_proposal(&page(&repo, &[]), PROPOSAL);
    for words in ["partner-platform", TAKES] {
        assert!(part.contains(words), "{words:?}:\n{part}");
    }
}

// behavior-alpha-14-mechanisms: With no map that lists the change, the page says "no initiative's map lists this change"
#[test]
fn a_change_that_no_map_lists_is_said_to_be_so() {
    let repo = staff_change();
    add_map(&repo, "partner-platform", &[("coin-fines", "the section on coins", "")]);
    let part = under_proposal(&page(&repo, &[]), PROPOSAL);
    assert!(part.contains(UNLISTED), "{part}");
}

// behavior-alpha-14-mechanisms: When the maps of two initiatives list the change, the page names both, each with its row
#[test]
fn two_initiatives_that_list_the_change_are_both_named_with_their_rows() {
    let repo = staff_change();
    add_map(&repo, "instant-payouts", &[("staff-loans", "the section on instant loans", "")]);
    add_map(&repo, "partner-platform", &[("staff-loans", TAKES, AFTER)]);
    let part = under_proposal(&page(&repo, &[]), PROPOSAL);
    for words in ["instant-payouts", "the section on instant loans", "partner-platform", TAKES, AFTER] {
        assert!(part.contains(words), "{words:?}:\n{part}");
    }
}

// behavior-alpha-14-mechanisms: A row `initiative <name>` does not make the page name an initiative for a change called `<name>`
#[test]
fn a_row_of_a_child_initiative_names_no_initiative_on_the_page() {
    let repo = staff_change();
    add_map(&repo, "partner-platform", &[("initiative staff-loans", TAKES, AFTER)]);
    let part = under_proposal(&page(&repo, &[]), PROPOSAL);
    assert!(part.contains(UNLISTED), "{part}");
    assert!(!part.contains("partner-platform"), "{part}");
}

// behavior-alpha-14-mechanisms: With no proposal, the page names no initiative
#[test]
fn guard_a_page_with_no_proposal_names_no_initiative() {
    let repo = Repo::sample();
    add_proposal(&repo, "coin-fines", SECOND_PROPOSAL);
    add_map(&repo, "partner-platform", &[("coin-fines", TAKES, AFTER)]);
    repo.commit_all("a change that the target already has");
    on_branch(&repo);
    add_staff(&repo);
    let text = page(&repo, &[]).text();
    assert!(text.to_lowercase().contains("no proposal"), "{text}");
    for words in ["partner-platform", TAKES, UNLISTED] {
        assert!(!text.contains(words), "{words:?}:\n{text}");
    }
}

// behavior-alpha-14-mechanisms: In a code repository, the maps are read from the model checkout that `.azimuth/checkouts.toml` names
#[test]
fn a_code_repository_reads_the_maps_of_the_named_model_checkout() {
    let workspace = Workspace::new();
    let model = workspace.model.worktree_beside("change/payouts", "cli-reversal");
    let cli = workspace.cli.worktree_beside("change/payouts-cli", "cli-reversal");
    cli.write(CHECKOUTS_FILE, "payouts = \"../payouts\"\n");
    add_proposal(&model, "cli-reversal", "The cli is to show a reversed payout.");
    add_map(&model, "payout-reversals", &[("cli-reversal", "the section on the cli", "")]);
    model.commit_all("the proposal of the reversal");
    // The main clone of the model is not the checkout that the worktree names.
    add_map(&workspace.model, "payout-paging", &[("cli-reversal", "the section on pages", "")]);
    cli.append("cli/main.txt", "the command shows a reversal\n");
    let part = under_proposal(&page(&cli, &[]), "The cli is to show a reversed payout.");
    for words in ["payout-reversals", "the section on the cli"] {
        assert!(part.contains(words), "{words:?}:\n{part}");
    }
    assert!(!part.contains("payout-paging"), "{part}");
}

// A reading error

// behavior-alpha-14-mechanisms: On a reading error `azimuth change page` reports it and does not do its job
#[test]
fn a_reading_error_is_reported_and_no_page_is_written() {
    let repo = staff_change();
    repo.append(LENDING_SPEC, &format!("\n### Requirement: {LOAN_LIMIT}\nA second time.\nReason: the desk must say it once.\n"));
    repo.reading_errors();
    let output = change_page(&repo, &["--open"]);
    output.expect_status(2);
    assert!(output.text().contains(LENDING_SPEC), "{}", output.text());
    assert!(!repo.path(PAGE).exists(), "a page was written");
    assert!(opened(&repo, openers().0, false).is_empty());
}
