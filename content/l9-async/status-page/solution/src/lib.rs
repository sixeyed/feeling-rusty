//! Status page: is every service the company runs answering, and which
//! version is it on?
//!
//! Each service has an [`Endpoint`], a URL that answers with a little JSON
//! about itself, read into [`Health`]. [`check`] asks one endpoint how it is,
//! a [`Checker`] asks them all on a schedule and keeps the latest [`Check`]
//! of each on a [`Board`], and [`router`] is the web service that shows the
//! board to the world. [`run`] serves it until it's told to stop.

mod board;
mod checker;
mod client;
mod endpoint;
mod service;

pub use board::Board;
pub use checker::Checker;
pub use client::{check, client};
pub use endpoint::{Check, Endpoint, Health, Problem, Status};
pub use service::{router, run};
