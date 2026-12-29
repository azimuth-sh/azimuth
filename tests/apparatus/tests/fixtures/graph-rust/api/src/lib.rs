pub mod payouts;
pub mod retry;

pub trait Endpoint {
    fn route(&self) -> &'static str;

    fn register(&self, routes: &mut Vec<&'static str>) {
        routes.push(self.route());
    }
}

pub trait Rule {
    fn allows(&self, amount: u64) -> bool;
}

pub trait Handler<T> {
    fn handle(&self, event: &T);
}

pub trait Auditable {}

#[macro_export]
macro_rules! submit {
    ($endpoint:expr) => {
        const _: &dyn $crate::Endpoint = $endpoint;
    };
}

pub fn endpoints() -> [&'static dyn Endpoint; 2] {
    [
        &payouts::approve_payout::ApprovePayout,
        &payouts::reject_payout::RejectPayout,
    ]
}

pub fn limit() -> u64 {
    1000
}
