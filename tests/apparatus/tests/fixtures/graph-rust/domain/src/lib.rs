pub struct PayoutSchedule;

impl PayoutSchedule {
    pub fn next(day: u32) -> u32 {
        day + 1
    }
}
