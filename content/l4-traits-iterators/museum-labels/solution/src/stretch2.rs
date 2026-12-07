//! The gallery guide: a gallery's exhibits listed one to a line, and signs
//! that are just text.

use std::fmt;

use crate::Exhibit;

/// The exhibits in one gallery, in the order a visitor walks past them.
#[derive(Debug, Clone, PartialEq)]
pub struct Gallery(pub Vec<Exhibit>);

impl fmt::Display for Gallery {
    /// How many exhibits there are, then each one on a line of its own:
    ///
    /// ```text
    /// 2 exhibits
    /// - Brass sextant (1790)
    /// - Ship's compass (1820)
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let exhibits = &self.0;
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
