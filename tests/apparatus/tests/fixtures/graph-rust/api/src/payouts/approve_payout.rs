use std::net::TcpStream;

use payouts_domain::PayoutSchedule;

use crate::payouts::policy;
use crate::Endpoint;

pub struct ApprovePayout;

pub struct Receipt {
    pub amount: u64,
    pub email: &'static str,
    pub paid_on: u32,
}

impl Endpoint for ApprovePayout {
    fn route(&self) -> &'static str {
        "/api/payouts"
    }
}

crate::submit!(&ApprovePayout);

impl ApprovePayout {
    pub fn handle(amount: u64, bank: &str) -> Option<Receipt> {
        if !policy::check_amount(amount) {
            return None;
        }
        let limit = std::env::var("PAYOUTS_LIMIT").ok();
        let _sent = TcpStream::connect(format!("{bank}:{amount}"));
        let _fee: u64 = include!("approve_payout/fee.in");
        let _seal: &[u8] = include_bytes!("approve_payout/seal.bin");
        drop(limit);
        Some(Receipt {
            amount,
            email: include_str!("approve_payout/approval_email.txt"),
            paid_on: PayoutSchedule::next(1),
        })
    }
}

#[cfg(test)]
mod tests;
