<!-- stage: core -->
The title is worked out in the macro, so the impl it writes holds nothing but literals:

```rust
pub fn derive_badge(input: DeriveInput) -> syn::Result<TokenStream> {
    let name = &input.ident;
    let title = title_for(&name.to_string());
    Ok(quote! {
        impl ::l10_name_badge::Badge for #name {
            const TITLE: &'static str = #title;

            fn badge(&self) -> ::std::string::String {
                ::std::string::String::from(#title)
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
```

The thing to keep straight in a procedural macro is which code runs when. `title_for` is ordinary Rust that runs inside the compiler, once per `#[derive(Badge)]`, and it can do anything a program can. What `quote!` writes runs later, in the user's program. Interpolating the `String` with `#title` puts `"KEYNOTE SPEAKER"` straight into the generated code, so the constant is a literal and `badge` has no work left to do. A macro that wrote `stringify!(#name)` and split it up at run time would get the badge right and couldn't give a `const`.

The full paths matter more than they look. A derive's output is unhygienic, as the Reference puts it: it behaves as if it were typed in the user's file, so a bare `String` means whatever `String` is in scope there, and a bare `Badge` only works if the user imported the trait. `::std::string::String` and `::l10_name_badge::Badge` work wherever the derive is used. The cost is that this derive only works for users of `l10_name_badge` under that name, which is why the trait and the derive are published together, through the `pub use`.

`ident.to_string()` on a raw identifier such as `r#Match` would include the `r#`; `syn::ext::IdentExt::unraw` removes it, if a type ever needs one.

<!-- stage: stretch1 -->
The fields become two lists in the macro, and one repetition in the output:

```rust
let fields: Vec<&Field> = match &input.data {
    Data::Struct(data) => match &data.fields {
        Fields::Named(named) => named.named.iter().collect(),
        _ => Vec::new(),
    },
    _ => Vec::new(),
};
let labels: Vec<String> = fields.iter().map(|f| f.ident.as_ref().unwrap().to_string()).collect();
let members: Vec<&Ident> = fields.iter().map(|f| f.ident.as_ref().unwrap()).collect();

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
```

The repetition walks `labels` and `members` in step, so `Speaker` gets `format!("{}: {}", "name", self.name)` and the same for `talk`. Building an array and joining it keeps the generated code free of special cases: a unit struct's array has only the title, and there's no `let mut` string to push lines onto that a struct without fields would never change. The label goes in as an argument, not as part of the format string, so a label with `{` in it can't break the `format!`.

`split_for_impl` is the piece that's easy to miss. `impl<'a> Badge for DayVisitor<'a>` needs the parameters twice, with the bounds only on the first, and a `where` clause after; the three values print exactly those. The bounds the user wrote come along, so `T: fmt::Display` on `Exhibitor` is what lets `self.stand` be formatted; `fmt` there is the user's own token, carried over with its span, so it resolves in their file as they wrote it. A name the macro makes up itself, such as a local variable in the generated code, could be given `Span::mixed_site()` to keep it from clashing with the user's names; this macro writes none.

A field that isn't `Display` is an E0277 pointing at `#[derive(Badge)]`, because the generated tokens carry the derive's span. `quote::quote_spanned!(field.ty.span()=> ...)`, with `syn::spanned::Spanned` imported for `.span()`, gives a field's line the field's span, so the error points at the field's line instead. The `unwrap`s here are safe because named fields always have names; stretch 3 makes the other arms errors.

<!-- stage: stretch2 -->
Each field's attributes become a small struct of options, read with `syn`'s parser:

```rust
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
                    Err(meta.error("unknown badge option"))
                }
            })?;
        }
        Ok(options)
    }
}
```

And in `derive_badge`, while the two lists are gathered:

```rust
for field in fields {
    let options = FieldOptions::read(field)?;
    if options.skip {
        continue;
    }
    let ident = field.ident.as_ref().expect("a named field has a name");
    labels.push(options.label.unwrap_or_else(|| ident.to_string()));
    members.push(ident);
}
```

`attributes(badge)` in `lib.rs` is half the job. A derive can't remove attributes from the item it's given, and the item stays in the user's code after the derive has run, so the compiler has to be told that `#[badge]` is a name it should accept and ignore. That declaration is what makes it a helper attribute, an inert one that any macro on the item can read.

The skip has to happen in the macro, not in the generated code: a skipped field leaves no trace in the impl, which is why a `Vec<String>` can be skipped at all. A generated `if` around the line would still have to format the field, and wouldn't compile.

`parse_nested_meta` does the work of a parser you'd otherwise write by hand: it splits the options at commas, handles `name` and `name = value`, and gives each error a span. `LitStr::value` gives the string without its quotes and with its escapes worked out, which matching on the attribute's text wouldn't. Doc comments are attributes too, with the path `doc`, so checking the path first is what lets them through.

<!-- stage: stretch3 -->
The kinds of type that can't have a badge are refused where the macro first looks at them:

```rust
const NEEDS: &str = "a badge needs a struct with named fields";

let fields: Vec<&Field> = match &input.data {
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
```

And the last branch of the attribute parser names what it was given:

```rust
let path = &meta.path;
let option = quote!(#path).to_string().replace(' ', "");
Err(meta.error(format!(
    "unknown badge option `{option}`: expected `skip` or `label = \"...\"`"
)))
```

The docs on the trait show the derive working, and an enum failing:

````rust
/// ```compile_fail
/// use l10_name_badge::Badge;
///
/// #[derive(Badge)]
/// enum Lanyard {
///     Red,
///     Blue,
/// }
/// ```
````

A macro has two ways to report a problem, the Reference says: panic, or emit `compile_error!`. A panic works, in that the build fails, but the user sees "proc-macro derive panicked" pointing at the derive, with no clue which field or why. A `syn::Error` carries its own span, and `into_compile_error` turns it into a `compile_error!` call with that span, so the compiler underlines the `enum` or the `colour` the user wrote. That's what "an error a user can act on" means: the message says what to do, and the span says where.

The span tests are what separate the two. `Span::call_site()` points at the derive, the same as a panic. `new_spanned(&input, ..)` covers the whole item, starting at its first attribute. `syn` errors from `meta.value()?.parse()?` already carry the right span, which is why the `?`s were enough for `label = 5`; `unwrap` there would panic instead.

The `compile_fail` doc test shows the real compiler refusing an enum, which the unit-style tests can't, but it passes on any error at all: a missing `use` would pass it too. Together, the doc test proves the build fails, and the tests on `derive_badge` prove why. Attribute macros (`#[proc_macro_attribute]`) and function-like ones (`#[proc_macro]`) are written the same way, with `syn` and `quote`; they differ in what they're given and that an attribute macro replaces the item rather than adding to it.
