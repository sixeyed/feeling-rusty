//! Properties: rules that should hold for every input. proptest makes up
//! the inputs, 256 for each property, and checks the rule against each one.

use proptest::prelude::*;

proptest! {
    // Failure persistence is off, so a failing property doesn't leave a
    // file behind that replays the failure next time. The brief says why.
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn reversing_a_list_twice_gives_it_back(list in prop::collection::vec(any::<u32>(), 0..20)) {
        let mut twice = list.clone();
        twice.reverse();
        twice.reverse();
        prop_assert_eq!(twice, list);
    }

    // Your properties go here, each with #[test] above it.
}
