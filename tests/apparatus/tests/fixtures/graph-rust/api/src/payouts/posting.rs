use crate::payouts::ledger::Ledger;

pub fn post<L: Ledger>(ledger: &L) {
    ledger.record(2);
}
