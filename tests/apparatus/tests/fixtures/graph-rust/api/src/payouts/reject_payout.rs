use crate::Endpoint;

pub struct RejectPayout;

impl Endpoint for RejectPayout {
    fn route(&self) -> &'static str {
        "/api/payouts/rejected"
    }
}

crate::submit!(&RejectPayout);

#[cfg(test)]
mod tests {
    use super::RejectPayout;
    use crate::Endpoint;

    #[test]
    fn a_rejection_has_its_own_route() {
        assert_eq!(RejectPayout.route(), "/api/payouts/rejected");
    }
}
