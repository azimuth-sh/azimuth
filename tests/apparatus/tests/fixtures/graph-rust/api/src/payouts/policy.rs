pub fn check_amount(amount: u64) -> bool {
    amount <= crate::limit()
}

#[cfg(test)]
pub fn allowed_in_a_test(amount: u64) -> bool {
    use crate::Rule;
    super::Approval.allows(amount)
}
