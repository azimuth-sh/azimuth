use api::testing::Client;

fn open(path: &str) {
    Client.get(path);
}

#[test]
fn the_summary_is_opened() {
    open("/api/payouts/summary");
}
