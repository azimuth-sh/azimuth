use api::testing::Client;

#[test]
fn each_payout_is_opened() {
    Client.get("/api/payouts/pending");
    for _ in 0..3 {
        Client.get("/api/payouts/in-the-loop");
    }
}
