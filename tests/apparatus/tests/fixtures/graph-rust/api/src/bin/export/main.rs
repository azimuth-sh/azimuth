struct Silent;

impl api::payouts::ledger::Ledger for Silent {
    fn record(&self, _amount: u64) {}
}

fn main() {
    api::payouts::booking::book(&Silent);
}
