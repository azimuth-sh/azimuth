use api::testing::Client;
use http::Method;

#[test]
fn a_payout_is_approved() {
    Client.request(Method::POST, "/api/payouts/8/approve");
}
