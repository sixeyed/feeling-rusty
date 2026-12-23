//! What `#[derive(Badge)]` expands to.
//!
//! Stretch 3's tests compile this file on its own, so it uses only `syn`,
//! `quote` and `proc_macro2`, and nothing else from this crate.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Field, Fields, LitStr};

/// Why a type can't have a badge: the part after the colon in every error.
const NEEDS: &str = "a badge needs a struct with named fields";

/// The `impl Badge` for the struct in `input`, or an error saying why there
/// can't be one.
pub fn derive_badge(input: DeriveInput) -> syn::Result<TokenStream> {
    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(named) => named.named.iter().collect(),
            Fields::Unit => Vec::new(),
            Fields::Unnamed(unnamed) => {
                return Err(syn::Error::new_spanned(
                    unnamed,
                    format!("Badge can't be derived for a tuple struct: {NEEDS}"),
                ))
            }
        },
        Data::Enum(data) => {
            return Err(syn::Error::new(
                data.enum_token.span,
                format!("Badge can't be derived for an enum: {NEEDS}"),
            ))
        }
        Data::Union(data) => {
            return Err(syn::Error::new(
                data.union_token.span,
                format!("Badge can't be derived for a union: {NEEDS}"),
            ))
        }
    };

    let mut labels = Vec::new();
    let mut members = Vec::new();
    for field in fields {
        let options = FieldOptions::read(field)?;
        if options.skip {
            continue;
        }
        let ident = field.ident.as_ref().expect("a named field has a name");
        labels.push(options.label.unwrap_or_else(|| ident.to_string()));
        members.push(ident);
    }

    let name = &input.ident;
    let title = title_for(&name.to_string());
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics ::l10_name_badge::Badge for #name #type_generics #where_clause {
            const TITLE: &'static str = #title;

            fn badge(&self) -> ::std::string::String {
                [
                    ::std::string::String::from(#title),
                    #( ::std::format!("{}: {}", #labels, self.#members), )*
                ]
                .join("\n")
            }
        }
    })
}

/// A type's name as a badge's heading: `KeynoteSpeaker` is `KEYNOTE SPEAKER`.
fn title_for(name: &str) -> String {
    let mut title = String::new();
    for (index, letter) in name.chars().enumerate() {
        if index > 0 && letter.is_uppercase() {
            title.push(' ');
        }
        title.extend(letter.to_uppercase());
    }
    title
}

/// What a field's `#[badge(...)]` attributes ask for.
#[derive(Default)]
struct FieldOptions {
    skip: bool,
    label: Option<String>,
}

impl FieldOptions {
    fn read(field: &Field) -> syn::Result<FieldOptions> {
        let mut options = FieldOptions::default();
        for attr in &field.attrs {
            if !attr.path().is_ident("badge") {
                continue;
            }
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("skip") {
                    options.skip = true;
                    Ok(())
                } else if meta.path.is_ident("label") {
                    let label: LitStr = meta.value()?.parse()?;
                    options.label = Some(label.value());
                    Ok(())
                } else {
                    let path = &meta.path;
                    let option = quote!(#path).to_string().replace(' ', "");
                    Err(meta.error(format!(
                        "unknown badge option `{option}`: expected `skip` or `label = \"...\"`"
                    )))
                }
            })?;
        }
        Ok(options)
    }
}
