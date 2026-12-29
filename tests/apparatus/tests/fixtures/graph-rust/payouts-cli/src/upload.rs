#[cfg(feature = "s3")]
pub fn upload(amount: u64) -> u64 {
    payouts_tools::checksum(amount)
}
