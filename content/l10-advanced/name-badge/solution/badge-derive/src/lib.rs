//! `#[derive(Badge)]`, for the `l10-name-badge` crate.
//!
//! This file is the macro's front door: the compiler calls `derive` with the
//! tokens of the struct the derive is on. The work is in `expand.rs`, in
//! terms of `proc_macro2` rather than the compiler's own `proc_macro`, so
//! that it can be tested outside the compiler.

use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput};

mod expand;

/// Writes `impl Badge` for a struct with named fields. A field marked
/// `#[badge(skip)]` is left off the badge, and `#[badge(label = "...")]`
/// prints a field under another name.
#[proc_macro_derive(Badge, attributes(badge))]
pub fn derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand::derive_badge(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
