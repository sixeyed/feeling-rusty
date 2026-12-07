//! Labels for everything printable.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch3;`.

use std::fmt;

use crate::stretch1::Label;

/// Anything that can be displayed can have a label: the trait's default
/// `label` does the work, so there's nothing to write in the block.
impl<T: fmt::Display> Label for T {}
