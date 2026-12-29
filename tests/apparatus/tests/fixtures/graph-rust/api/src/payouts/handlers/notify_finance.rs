use crate::payouts::events::PayoutApproved;
use crate::Handler;

pub struct NotifyFinance;

impl Handler<PayoutApproved> for NotifyFinance {
    fn handle(&self, _event: &PayoutApproved) {}
}
