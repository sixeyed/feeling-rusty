//! Status page: is every service the company runs answering, and which
//! version is it on?
//!
//! Each service has an [`Endpoint`], a URL that answers with a little JSON
//! about itself, read into [`Health`]. A [`Board`] keeps the latest
//! [`Check`] of every endpoint, and [`router`] is the web service that shows
//! the board to the world.

mod board;
mod endpoint;
mod service;

pub use board::Board;
pub use endpoint::{Check, Endpoint, Health, Problem, Status};
pub use service::router;
