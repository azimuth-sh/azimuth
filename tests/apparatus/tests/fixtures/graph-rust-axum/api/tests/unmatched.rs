use api::testing::Client;

#[test]
fn one_call_is_picked_out_and_one_is_not() {
    Client.get("/api/payouts/matched");
    Client.put("/api/payouts/unmatched");
}
