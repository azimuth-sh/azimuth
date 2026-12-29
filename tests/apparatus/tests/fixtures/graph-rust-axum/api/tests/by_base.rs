use api::testing::Session;

#[test]
fn a_payout_is_shown() {
    let base = "http://api";
    let id = 42;
    Session.get(format!("{base}/api/payouts/{id}"));
}
