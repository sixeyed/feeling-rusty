//! The phrase book inside the Roamwell pocket translator.
//!
//! The translator's firmware is written in C. This crate keeps the phrases,
//! and `ffi` is where the two languages meet.

#![deny(clippy::undocumented_unsafe_blocks, clippy::missing_safety_doc)]

pub mod book;
pub mod ffi;

pub use book::PhraseBook;
