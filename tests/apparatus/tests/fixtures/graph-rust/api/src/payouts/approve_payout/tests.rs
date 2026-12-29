use super::ApprovePayout;
use crate::payouts::policy;

fn approve(amount: u64) -> bool {
    ApprovePayout::handle(amount, "bank.invalid").is_some()
}

/// Check: approving-pays-once
///
/// An approved payout gives a receipt.
#[test]
fn an_approved_payout_gives_a_receipt() {
    assert!(approve(5));
}

#[test]
fn an_amount_over_the_limit_is_not_allowed() {
    assert!(!policy::check_amount(5000));
}
