//! The review limit of the invented payouts product: a payout above the limit waits for a person.

pub const REVIEW_LIMIT_CENTS: u64 = 100_000;

pub fn waits_for_review(cents: u64) -> bool {
    cents > REVIEW_LIMIT_CENTS
}

pub fn whole_cents(thousandths_of_a_cent: u64) -> u64 {
    thousandths_of_a_cent / 1000
}
