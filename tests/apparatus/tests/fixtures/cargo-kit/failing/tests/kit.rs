/// Check: kit-test-must-fail
#[test]
fn fails_by_design() {
    assert_eq!(1 + 1, 3);
}

/// Check: kit-test-must-pass
#[test]
fn passes_by_design() {
    assert_eq!(1 + 1, 2);
}
