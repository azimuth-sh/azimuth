use api::testing::Page;

#[test]
fn a_row_leads_to_a_path() {
    Page.lands_at("/payouts/41");
}

#[test]
fn a_row_leads_to_a_glob() {
    Page.wait_for_url("**/payouts/42?tab=history#top");
}

#[test]
fn a_row_leads_to_a_plain_pattern() {
    Page.url_matches("/payouts/43");
}
