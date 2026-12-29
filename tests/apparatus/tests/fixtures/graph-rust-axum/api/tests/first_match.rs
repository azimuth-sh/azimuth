use api::testing::Client;

#[test]
fn a_payout_is_deleted() {
    Client.delete("/api/payouts/7");
}
