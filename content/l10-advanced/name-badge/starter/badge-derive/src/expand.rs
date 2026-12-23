//! What `#[derive(Badge)]` expands to.
//!
//! Stretch 3's tests compile this file on its own, so it uses only `syn`,
//! `quote` and `proc_macro2`, and nothing else from this crate.

use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

/// The `impl Badge` for the struct in `input`, or an error saying why there
/// can't be one.
pub fn derive_badge(input: DeriveInput) -> syn::Result<TokenStream> {
    let name = &input.ident;
    Ok(quote! {
        impl ::l10_name_badge::Badge for #name {
            const TITLE: &'static str = "";

            fn badge(&self) -> ::std::string::String {
                ::std::todo!("write the badge for {}", ::std::stringify!(#name))
            }
        }
    })
}
