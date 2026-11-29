/// Check: kit-marker-must-be-listed
#[test]
fn is_marked_and_listed() {}

#[test]
fn is_not_marked_and_not_listed() {}

/// Check: kit-module-marker-must-be-listed
mod group {
    #[test]
    fn first_of_the_group() {}

    #[test]
    fn second_of_the_group() {}
}
