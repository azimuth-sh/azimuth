use payouts_tools::{format_amount, Formatter};

pub struct Csv;

impl Formatter for Csv {
    fn format(&self, amount: u64) -> String {
        format!("amount,{amount}")
    }
}

pub fn total(amount: u64) -> String {
    format_amount(amount)
}

#[cfg(test)]
mod tests;
