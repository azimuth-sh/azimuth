use api::testing::Client;

fn computed_route() -> String {
    ["/api", "payouts"].join("/")
}

#[test]
fn a_computed_route_is_called() {
    Client.get(computed_route());
}
