use crate::payouts::ledger::Ledger;

pub fn book(ledger: &dyn Ledger) {
    ledger.record(1);
}
