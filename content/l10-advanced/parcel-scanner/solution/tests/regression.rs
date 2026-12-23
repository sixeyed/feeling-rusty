//! The crash the scan found, shrunk by hand to the one line that matters.

use l10_parcel_scanner::{parse_label, LabelError};

#[test]
fn a_tracking_number_starting_with_a_dash_is_refused_not_a_crash() {
    assert_eq!(
        parse_label("tracking: —L990291").err(),
        Some(LabelError::BadTracking)
    );
}
