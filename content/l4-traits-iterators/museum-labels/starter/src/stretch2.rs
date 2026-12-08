//! The gallery guide: a gallery's exhibits listed one to a line, and signs
//! that are just text.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch2;`.

use std::fmt;

use crate::stretch1::Label;
use crate::Exhibit;

/// The guide to a gallery: how many exhibits there are, then each one on a
/// line of its own.
impl fmt::Display for Vec<Exhibit> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let exhibits = self;
        let noun = if exhibits.len() == 1 {
            "exhibit"
        } else {
            "exhibits"
        };
        write!(f, "{} {noun}", exhibits.len())?;
        for exhibit in exhibits {
            write!(f, "\n- {exhibit}")?;
        }
        Ok(())
    }
}

// Signs are plain text, and they need labels too.
