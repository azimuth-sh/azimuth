pub trait Ledger {
    fn record(&self, amount: u64);
}
