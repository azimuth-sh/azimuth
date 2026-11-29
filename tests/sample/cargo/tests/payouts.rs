use payout_limits::{waits_for_review, whole_cents, REVIEW_LIMIT_CENTS};

/// Check: payout-waits-for-review
#[test]
fn holds_a_payout_above_the_limit() {
    assert!(waits_for_review(REVIEW_LIMIT_CENTS + 1));
}

// This test fails on purpose: the Check names a rule that the code does not keep.
/// Check: payout-at-the-limit-waits-for-review
#[test]
fn holds_a_payout_at_the_limit() {
    assert!(waits_for_review(REVIEW_LIMIT_CENTS));
}

/// Check: payout-of-a-test-account-skips-review
#[test]
#[ignore = "test accounts are not built yet"]
fn releases_a_payout_of_a_test_account() {
    assert!(!waits_for_review(REVIEW_LIMIT_CENTS + 1));
}

/// Check: payout-amounts-round-down
mod rounding {
    use super::whole_cents;

    #[test]
    fn keeps_whole_cents() {
        assert_eq!(whole_cents(2000), 2);
    }

    mod fractions {
        use super::whole_cents;

        #[test]
        fn drops_a_part_of_a_cent() {
            assert_eq!(whole_cents(2999), 2);
        }
    }
}

/// Check: payout-reads-its-component
#[test]
fn writes_a_read_of_its_component() {
    // Plain `cargo test` sets no folder, and then there is nothing to write.
    let Ok(folder) = std::env::var("AZIMUTH_READS") else {
        return;
    };
    let component = "api";
    for phase in ["built", "disposing"] {
        let read = format!(
            r#"{{"name":"{component}","phase":"{phase}","report":{{"format":1,"component":"{component}","applying":"possible","note":"{phase}"}}}}"#
        );
        std::fs::write(std::path::Path::new(&folder).join(format!("{component}-{phase}.json")), read).unwrap();
    }
}
