//! The library inside a ceiling-mounted smoke and carbon monoxide alarm.
//!
//! The sensor sends a frame every few seconds. A [`Reading`] holds one frame,
//! and an [`Alarm`] decides from it whether to sound. When something in the
//! alarm panics, the crash module writes a line about it to a [`CrashLog`].

#![warn(clippy::allow_attributes)]
#![warn(clippy::allow_attributes_without_reason)]

mod alarm;
mod crash;
mod reading;

pub use alarm::{Alarm, Alert};
pub use crash::{crash_line, report_crashes, CrashLog};
pub use reading::Reading;

/// The version, and what this build of the library was built with.
pub fn build_info() -> String {
    let celsius = if cfg!(feature = "celsius") {
        "on"
    } else {
        "off"
    };
    let checks = if cfg!(debug_assertions) { "on" } else { "off" };
    format!(
        "smoke alarm {}, celsius {celsius}, sequence checks {checks}",
        env!("CARGO_PKG_VERSION")
    )
}
