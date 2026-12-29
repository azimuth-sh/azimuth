pub trait Formatter {
    fn format(&self, amount: u64) -> String;
}

/// Writes an amount in cents.
#[must_use]
pub fn format_amount(amount: u64) -> String {
    format!("{amount} ct")
}

pub fn checksum(amount: u64) -> u64 {
    amount % 97
}
