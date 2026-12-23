//! Bus tracker: where Fellside Buses' buses are, from the positions they
//! report.
//!
//! Every bus reports a [`Position`] as it passes a stop. A [`Board`] keeps
//! the latest position of each bus, and [`replay`] builds one from a day's
//! positions that have already been collected. The rest of the crate reads
//! positions as they arrive: as a stream from a depot's feed, filtered and
//! merged into alerts, looked up against the routes, and through the
//! [`Feed`] trait from any source at all.

mod alerts;
mod board;
mod bus;
mod feed;
mod routes;
mod tracking;

pub use alerts::{late_buses, Late};
pub use board::{replay, Board};
pub use bus::{clock, Position};
pub use feed::{spawn_tracker, track_feed, Feed};
pub use routes::{with_routes, Sighting};
pub use tracking::{first_sighting, positions, track};
