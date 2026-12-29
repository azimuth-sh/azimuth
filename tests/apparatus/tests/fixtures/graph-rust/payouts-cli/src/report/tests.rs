#[test]
fn a_total_is_written_in_cents() {
    assert_eq!(payouts_tools::format_amount(5), "5 ct");
}
