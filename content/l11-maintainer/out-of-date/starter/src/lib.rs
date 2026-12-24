//! The root of the hourline workspace.
//!
//! This package is never published. It exists so that the workspace has a
//! package at its root to hold the end-to-end tests in `tests/`, which drive
//! the three crates together: `hourline-core` reads timesheets,
//! `hourline-report` totals and renders them, and `hourline-cli` is the
//! `hourline` command. The code itself is under `crates/`.
