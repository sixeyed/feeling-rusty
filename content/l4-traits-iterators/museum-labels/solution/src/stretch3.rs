//! Labels for everything printable.

use std::fmt;

use crate::stretch1::Label;

/// Anything that can be displayed can have a label: the trait's default
/// `label` does the work, so there's nothing to write in the block.
impl<T: fmt::Display> Label for T {}
