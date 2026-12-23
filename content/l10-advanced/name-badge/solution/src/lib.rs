//! Name badge: the badges for the Ferris Fair, a small conference that
//! prints a badge for everyone who comes through the door.
//!
//! Every kind of person at the fair is a struct, and `#[derive(Badge)]`
//! writes the code that prints their badge. The derive lives in the
//! `badge-derive` crate beside this one; this crate defines the trait and
//! passes the derive on, so users only ever depend on `l10-name-badge`.

#![forbid(unsafe_code)]

pub use badge_derive::Badge;

/// Something with a badge to print. Derive it with `#[derive(Badge)]`.
///
/// Each named field gets a line, `name: value`, shown with its `Display`.
/// `#[badge(skip)]` leaves a field off, and `#[badge(label = "...")]` prints
/// it under another name:
///
/// ```
/// use l10_name_badge::Badge;
///
/// #[derive(Badge)]
/// struct CloakroomAttendant {
///     name: String,
///     #[badge(label = "Desk")]
///     desk: u8,
///     #[badge(skip)]
///     phone: String,
/// }
///
/// let attendant = CloakroomAttendant {
///     name: "Kit".to_string(),
///     desk: 2,
///     phone: "0123".to_string(),
/// };
/// assert_eq!(CloakroomAttendant::TITLE, "CLOAKROOM ATTENDANT");
/// assert_eq!(attendant.badge(), "CLOAKROOM ATTENDANT\nname: Kit\nDesk: 2");
/// # let _ = attendant.phone;
/// ```
///
/// A badge needs a struct with named fields, so an enum doesn't compile:
///
/// ```compile_fail
/// use l10_name_badge::Badge;
///
/// #[derive(Badge)]
/// enum Lanyard {
///     Red,
///     Blue,
/// }
/// ```
pub trait Badge {
    /// The badge's heading: the type's name in capitals, with a space
    /// before every word after the first.
    const TITLE: &'static str;

    /// The whole badge, one line per item, the title first.
    fn badge(&self) -> String;
}
