pub mod approve_payout;
pub mod booking;
pub mod events;
pub mod handlers {
    pub mod notify_finance;
}
pub mod ledger;
pub mod policy;
pub mod posting;
pub mod reject_payout;

use crate::{Auditable, Rule};

pub struct Approval;

impl Rule for Approval {
    fn allows(&self, amount: u64) -> bool {
        amount > 0
    }
}

impl Auditable for Approval {}
