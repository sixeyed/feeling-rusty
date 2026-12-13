//! Properties: rules that should hold for every input. proptest makes up
//! the inputs, 256 for each property, and checks the rule against each one.

use l8_energy_bill::{format_pounds, instalments, parse_pounds};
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

    #[test]
    fn instalments_add_up_to_the_total(total in 0..=10_000_000u64, months in 1..=12u32) {
        let paid: u64 = instalments(total, months).iter().sum();
        prop_assert_eq!(paid, total);
    }

    #[test]
    fn formatting_then_parsing_gives_the_amount_back(pence in 0..=10_000_000u64) {
        prop_assert_eq!(parse_pounds(&format_pounds(pence)), Some(pence));
    }
}
