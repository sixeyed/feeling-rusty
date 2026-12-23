The Ferris Fair is a small conference, and everyone who comes through the door gets a badge: speakers, volunteers, exhibitors, the press. Each kind of person is a struct in the fair's code, and nobody wants to write the badge-printing code by hand for every one. Over four stages you'll write `#[derive(Badge)]`, a procedural macro that writes it for them: first a badge with the type's name on it, then a line for every field, then an attribute to leave a field off or print it under another name, and last, errors that tell a user what they did wrong and where.

**The crate.** The starter is a workspace of two crates, because a procedural macro has to live in a crate of its own:

- `l10-name-badge`, at the root, is what users depend on. Its `src/lib.rs` defines the `Badge` trait and passes the derive on with `pub use badge_derive::Badge;`. You'll only touch it in stretch 3, to add docs.
- `badge-derive`, in the `badge-derive/` folder, is the macro. Its `Cargo.toml` has `[lib] proc-macro = true`, and it depends on `syn` 2 (to parse Rust code), `quote` 1 (to write it) and `proc-macro2` 1. The compiler won't let a crate like this export anything but macros, and a crate can't use the macros it defines, which is why there are two.

The editor lists the macro's files after `src/` and `tests/`: `badge-derive/src/lib.rs` and `badge-derive/src/expand.rs`. `lib.rs` there is the macro's front door, and it's finished except for one change in stretch 2. The work is in `expand.rs`:

```rust
pub fn derive_badge(input: DeriveInput) -> syn::Result<TokenStream>
```

`lib.rs` parses the compiler's tokens into a `syn::DeriveInput` and calls `derive_badge`; if that gives back an error, `into_compile_error` turns it into a compile error for the user. Keeping the work in a function of `proc_macro2` types, not the compiler's own `proc_macro` ones, is the usual way to write a macro you can test, and stretch 3's tests call it directly.

**Keep `expand.rs` to itself.** Stretch 3's tests compile `expand.rs` a second time, as a module of the test crate, so it can only use what it would find there: `syn`, `quote`, `proc_macro2`, `std`, and modules of its own. Splitting it is fine: `mod options;` in `expand.rs` with the code in `badge-derive/src/expand/options.rs` works in both crates. What doesn't work is reaching outside it. `crate::` and `super::` mean the test crate there, not `badge-derive`, and `proc_macro` is only in scope in a proc-macro crate, and only works while a macro runs. You'll see it only in stretch 3, as errors that point at `tests/../badge-derive/src/expand.rs`: **E0425** "cannot find function `...` in the crate root" (or "in module `super`"), and **E0432** "unresolved import `proc_macro`". Move whatever it was into `expand.rs` or a module under `expand/`.

**The first build** compiles `syn` twice, once for the macro and once for stretch 3's tests, which takes a few seconds. After that, each change to the macro rebuilds only the macro and the tests.

**Seeing what you wrote.** A derive's output never appears in your files, and `cargo expand` isn't installed. To see it, print the tokens from the macro before returning them:

```rust
let tokens = quote! { /* ... */ };
eprintln!("{tokens}");
Ok(tokens)
```

It prints when the compiler runs the macro, while the tests are being built: in a terminal in the challenge's folder, `cargo test --test core` shows it every time you run it, until you take it out: cargo keeps what a build printed and shows it again when nothing has changed. The runner shows a build's output only when the build fails. Take the line out when you're done.

**When the macro goes wrong**, the errors mostly point at `#[derive(Badge)]` in the test file rather than at your code, because that's where the code you generated is. Three you're likely to meet, as rustc 1.100 prints them:

- A panic in the macro, such as a `todo!()` or an `unwrap()` on `None` in `derive_badge`, is "proc-macro derive panicked", with your panic's message under it as `= help: message: ...`. A `todo!()` inside the code you generate is different: that compiles, and panics when a test calls it.
- Generated code that isn't valid Rust is a parse error such as "expected one of `.`, `;`, `?`, `where`, or an operator, found keyword `fn`", followed by "proc-macro derive produced unparsable tokens". Print the tokens and look for the missing piece.
- A type error in the generated code, such as E0277 for a field that can't be shown, also lands on the `Badge` in `#[derive(Badge)]`.

<!-- stage: core -->
**A first derive.** A derive macro is a function the compiler calls with the tokens of the item the derive is on. It gives back new items, which the compiler adds after that item; it can't change the item itself. With `syn` and `quote`, a derive that gives a type a method returning its own name looks like this:

```rust
use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

pub fn derive_describe(input: DeriveInput) -> syn::Result<TokenStream> {
    let name = &input.ident;                  // the type's name, a syn::Ident
    let text = format!("this is {name}");     // worked out while compiling
    Ok(quote! {
        impl ::describe::Describe for #name {
            fn describe() -> &'static str {
                #text
            }
        }
    })
}
```

`quote!` writes Rust code as tokens, and `#name` drops a value in: an `Ident` goes in as a name, and a `String` goes in as a string literal, quotes and all. Everything around them is copied as written. A macro's output behaves as if it were typed where the derive is, in the user's crate, where `std` or the trait may not be imported, or may mean something else; so generated code names things by their full path, starting with `::`: `::std::string::String`, `::l10_name_badge::Badge`.

`DeriveInput` has the type's name in `ident`, its generic parameters in `generics`, its attributes in `attrs`, and what kind of type it is, with its fields, in `data`. The core only needs `ident`.

The trait, in the root crate's `src/lib.rs`:

```rust
pub trait Badge {
    const TITLE: &'static str;
    fn badge(&self) -> String;
}
```

Write `derive_badge` in `badge-derive/src/expand.rs` so that `#[derive(Badge)]` on a struct gives:

- `TITLE`: the type's name in capitals, with a space before every capital letter after the first. `Speaker` is `"SPEAKER"`, `KeynoteSpeaker` is `"KEYNOTE SPEAKER"`, `PressPassHolder` is `"PRESS PASS HOLDER"`, and `Track2Host` is `"TRACK2 HOST"` (only capitals start a word).
- `badge()`: for now, just the title.

`TITLE` is an associated constant, so it has to be a value the compiler knows: work the title out in the macro, while it compiles, and put it in the impl as a string literal. One test uses it in a `const` item, the way a constant can be used and a function call can't.

```rust
#[derive(Badge)]
struct KeynoteSpeaker;

assert_eq!(KeynoteSpeaker::TITLE, "KEYNOTE SPEAKER");
assert_eq!(KeynoteSpeaker.badge(), "KEYNOTE SPEAKER");
```

The starter's `derive_badge` already writes an impl, with a `TITLE` of `""` and a `badge` that panics with "not yet implemented: write the badge for KeynoteSpeaker", so the tests build and fail. The tests derive `Badge` on structs of their own, with different names, so only a macro that reads the name passes them. Some have fields; they don't go on the badge until stretch 1.

<!-- stage: stretch1 -->
**Walking the fields.** A badge now has a line for each field, `name: value`, in the order the fields are declared, after the title. Lines are joined with `\n`, with none at the end. Each value is shown with its `Display`, so a `&str` has no quotes and a `bool` is `true`:

```rust
#[derive(Badge)]
struct Attendee {
    name: &'static str,
    day: u8,
    vegetarian: bool,
}

let attendee = Attendee { name: "Sam Reyes", day: 2, vegetarian: true };
assert_eq!(attendee.badge(), "ATTENDEE\nname: Sam Reyes\nday: 2\nvegetarian: true");
```

A struct with no fields, `struct Steward;` or `struct Crew {}`, is still just the title. Tuple structs, whose fields have no names, are stretch 3's.

The fields are in `input.data`, an enum with a variant for each kind of type: `syn::Data::Struct`, `Data::Enum` and `Data::Union`. A struct's `fields` is another enum: `Fields::Named` (braces), `Fields::Unnamed` (a tuple struct) and `Fields::Unit`. Named fields are in `.named`, and each `syn::Field` has its name in `ident` (an `Option`, `None` only for a tuple struct's fields), its type in `ty` and its attributes in `attrs`.

`quote!` repeats with `#( ... )*`, like `macro_rules!`: the variables inside can be a `Vec`, a slice or any iterator, and they go round once per item, in step; `#( ... ),*` puts commas between the copies:

```rust
let names = vec![quote!(first), quote!(second)];
let values = vec![1, 2];
quote! { #( let #names = #values; )* }      // let first = 1i32; let second = 2i32;
```

`self.#ident` with a field's `Ident` reads that field. The generated code is ordinary Rust, so `::std::format!` builds a line, and an array of `String`s has a `join` method.

**Generic structs.** The tests derive on structs with a lifetime, `struct DayVisitor<'a> { name: &'a str, day: u8 }`, and with type parameters and bounds, `struct Exhibitor<T: fmt::Display>` and one with a `where` clause. The impl needs all of those, in three different places, and `syn` splits them for you:

```rust
let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
quote! {
    impl #impl_generics ::describe::Describe for #name #type_generics #where_clause { /* ... */ }
}
```

Without it, `impl Badge for #name` on `DayVisitor<'a>` is **E0726** "implicit elided lifetime not allowed here", and on `Exhibitor<T>` it's **E0107** "missing generics for struct `Exhibitor`" (this one points at the struct's name), with a label on the derive: "this derive macro might not support items with generic parameters".

<!-- stage: stretch2 -->
**A helper attribute.** Some fields don't belong on a badge, and some need a friendlier name. Two field attributes say so:

```rust
#[derive(Badge)]
struct Speaker<'a> {
    name: &'a str,
    #[badge(label = "Talk")]
    talk: &'a str,
    #[badge(skip)]
    slides: Vec<String>,
}
// "SPEAKER\nname: Ada Okafor\nTalk: Borrowing without tears"
```

- `#[badge(skip)]` leaves the field off the badge. Its value isn't touched, so its type needn't be `Display`: `Vec<String>` isn't, and the test only builds once the field is left out of the generated code. Until then it's **E0277** "`Vec<String>` doesn't implement `std::fmt::Display`", pointing at `#[derive(Badge)]`.
- `#[badge(label = "...")]` prints the field under that label in place of its name. A label is any string: `"Dietary needs (if any)"` is one.
- A field can have other attributes, such as a `///` doc comment (which the compiler hands you as a `#[doc = "..."]` attribute) or an `#[allow(..)]`, and they change nothing.

**Telling the compiler about `badge`.** `#[badge]` isn't an attribute Rust knows, and without help the tests stop with "cannot find attribute `badge` in this scope". A derive declares the helper attributes it reads in its `proc_macro_derive` line, which is in `badge-derive/src/lib.rs`:

```rust
#[proc_macro_derive(Describe, attributes(describe))]
```

The compiler then accepts `#[describe(...)]` inside an item that derives `Describe`, and leaves it for the macro to read.

**Reading it.** Each `syn::Attribute` in a field's `attrs` has a `path()`; `attr.path().is_ident("badge")` picks out yours. `attr.parse_nested_meta` parses the conventional `name` and `name = value` items inside the brackets, calling your closure once for each:

```rust
attr.parse_nested_meta(|meta| {
    if meta.path.is_ident("loud") {
        loud = true;
        Ok(())
    } else if meta.path.is_ident("prefix") {
        let text: syn::LitStr = meta.value()?.parse()?;   // after the `=`, a string literal
        prefix = Some(text.value());                      // the string, without its quotes
        Ok(())
    } else {
        Err(meta.error("unknown option"))
    }
})?;
```

`meta.value()` steps over the `=`, and `.parse()` reads what follows as the type you ask for. Every option you don't recognise should be an error, through `meta.error`; stretch 3 says what its message is. Turning the attribute into a string and searching it would pass this stage's tests, but not stretch 3's, which give the parser things it must refuse.

<!-- stage: stretch3 -->
**Errors a user can act on.** A badge needs a struct with named fields. Until now, an enum got a title-only badge or a panic; now each mistake is a `syn::Error`, with a message saying what's wrong and a span saying where, which `lib.rs` turns into a `compile_error!` for the user. `syn::Error::new(span, message)` takes a `Span`; `syn::Error::new_spanned(&node, message)` takes anything that can be printed as tokens and points at all of it. A keyword's token has its span in a field, such as `data.enum_token.span`, and an `Ident` has a `.span()` method.

`derive_badge` gives back `Err` with exactly these messages:

| Input | Message | Points at |
|---|---|---|
| an enum | `Badge can't be derived for an enum: a badge needs a struct with named fields` | the `enum` keyword or the type's name |
| a union | `Badge can't be derived for a union: a badge needs a struct with named fields` | the `union` keyword or the type's name |
| a tuple struct | `Badge can't be derived for a tuple struct: a badge needs a struct with named fields` | the `struct` keyword, the name, or the fields in brackets |
| `#[badge(colour = "red")]` | ``unknown badge option `colour`: expected `skip` or `label = "..."` `` | the option's name, `colour`; the message names whatever option was written |

And `#[badge(label = 5)]` or `#[badge(label)]` is an error too, not a panic. The message is `syn`'s, which the tests don't check.

To the user, a derive on an enum then reads:

```
error: Badge can't be derived for an enum: a badge needs a struct with named fields
 --> src/main.rs:5:5
  |
5 | pub enum Lanyard {
  |     ^^^^
```

**How the tests see it.** A test file can't watch the compiler fail, so these tests call `derive_badge` directly. `tests/stretch3.rs` compiles your `badge-derive/src/expand.rs` again, as a module of its own (a `#[path]` attribute on a module points it at `badge-derive/src/`), parses a type from a string with `syn::parse_str`, and reads the error's message and where its span starts, with `error.span().start()`. That's why the root crate has `syn`, `quote` and `proc-macro2` as dev-dependencies, the last with its `span-locations` feature, which gives a span a line and column outside the compiler. It's also why `expand.rs` keeps to itself, as the start of this brief says. The span tests turn away `Span::call_site()`, which points at the derive rather than the mistake, and a span over the whole input, which starts at its first attribute.

**A doc test that mustn't compile.** Add docs to the `Badge` trait in the root crate's `src/lib.rs` with two examples: one that derives `Badge` and shows a badge, and one, in a code block marked `compile_fail`, that derives `Badge` on an enum:

````rust
/// ```compile_fail
/// let total: u32 = "twelve";
/// ```
````

The stage's `doctest` check runs `cargo test --doc`: an ordinary example passes if it compiles and runs, and a `compile_fail` one passes if it fails to compile. A doc test is compiled as a separate crate, like a user's, so it names things with `use l10_name_badge::Badge;`. `compile_fail` passes on any compile error at all, a typo included, which is why the message and span are pinned by the tests above. One test also reads the `///` and `//!` lines of the `.rs` files under `src/` as text, and looks for a code block whose first line includes `compile_fail` and whose body has `derive(`, `Badge` and `enum` in it.
