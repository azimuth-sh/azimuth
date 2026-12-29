use api::testing::Client;

struct Payout {
    id: u64,
}

#[test]
fn the_lines_of_a_payout_are_read() {
    let origin = "http://api";
    let payout = Payout { id: 42 };
    let line = 3;
    Client.get(format!("{origin}/api/payouts/{}/lines/{line}", payout.id));
}

#[test]
fn a_month_is_exported() {
    let origin = "http://api";
    let month = "june";
    Client.get(format!("{origin}/api/payouts/export-{month}.csv"));
}
