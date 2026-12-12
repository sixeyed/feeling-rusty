Copperleaf Print quotes for business cards, flyers and posters, and all of its quoting code is in one `src/lib.rs`: nearly 300 lines of products, prices, order errors, order lines and baskets, one after another. It works, and the shop's website is happy with it. But every change means scrolling past everything else, and nothing stops one part of the file from reaching into another. This challenge organises the crate into modules and files, one stage at a time, without changing a penny of any quote.

<!-- stage: core -->
`src/lib.rs` has banners that mark out its parts. The public items, the ones a caller can use, are these:

```rust
pub enum Product { BusinessCards, Flyers, Posters }
impl Product {
    pub fn name(self) -> &'static str                      // "Flyers"
}
pub fn quote_order(order: &str) -> Result<String, OrderError>   // what the website calls

// Pricing
pub struct Quote { pub product: Product, pub copies: u32, pub setup_pence: u32,
                   pub printing_pence: u32, pub discount_pence: u32, pub total_pence: u32 }
pub fn quote(product: Product, copies: u32) -> Quote

// Order errors, order lines and baskets
pub enum OrderError { ... }
pub struct Job { pub product: Product, pub copies: u32 }
pub fn parse_line(line: &str) -> Result<Job, OrderError>
pub struct Basket { ... }
```

```rust
quote(Product::Flyers, 250).total_pence      // 3450: £12.00 setup, 250 at 9p
quote(Product::Flyers, 250).to_string()      // "Flyers x 250: £34.50"
quote_order("2 posters")                     // Ok("Posters x 2: £8.00\nDelivery: £4.95\nTotal: £12.95")
```

Before moving anything, look at the crate's shape. `cargo doc --open` builds the crate's documentation and opens it in your browser: the front page lists every public item, and each one links to its docs and its source. In your editor, *go to definition* (F12 in VS Code with rust-analyzer) jumps from a name to where it's defined, and *find all references*, on the same right-click menu, lists everything that uses it. Find all references on each pricing function tells you which ones the rest of the file calls.

A *module* is a named part of a crate, with its own items. `mod pricing;` in `src/lib.rs` declares a module called `pricing` and tells the compiler its code is in `src/pricing.rs`. The file holds the module's items and nothing else: no `mod pricing { }` around them. Every module has a path from the crate's root, which is `src/lib.rs`: inside the crate, `crate::pricing::quote`; from outside, such as from the tests, `l7_print_shop::pricing::quote`. Here's the shape on something that isn't a print shop, a crate for a garden:

```rust
// src/lib.rs, the crate root
pub mod weather;                  // the module's code is in src/weather.rs

use weather::Forecast;            // from here on, this file can say Forecast for weather::Forecast

pub struct Garden { ... }
pub fn plan_day(garden: &Garden) -> Forecast { weather::tomorrow() }
```

```rust
// src/weather.rs, the module crate::weather
use crate::Garden;                // a name from the crate root
use std::fmt;

pub struct Forecast { ... }
pub fn tomorrow() -> Forecast { ... }
fn pressure() -> u32 { ... }      // no pub: only weather can call it
```

Three rules are new here. Each file starts with nothing in scope but what it declares, so a `use` line at the top of `src/lib.rs` doesn't reach into `src/weather.rs`. An item without `pub` is private: only its own module, and modules inside that one, can use it. And `pub` on the `mod` line is what lets anyone outside the crate reach into the module at all.

Move everything under the pricing banner, from `Quote` down to `format_pence`, into `src/pricing.rs`, and declare it in `src/lib.rs` so that callers can reach it. `Product` and `quote_order` stay in `src/lib.rs`, as does everything below the pricing banner. The tests call `l7_print_shop::pricing::quote`, name `l7_print_shop::pricing::Quote`, and get products from `l7_print_shop::Product`. Every signature stays as it is.

Moving an item changes its path, so for now a caller who wrote `l7_print_shop::quote` has to write `l7_print_shop::pricing::quote`. Stretch 3 deals with that.

Every stage's tests also include `tests/behaviour/mod.rs`, a module of tests that quote whole orders through `quote_order`, the way the shop's website does. They pass on the starter, and every stage's tests run them again, so they catch a quote that the refactor has changed. This stage has one more check, a look at `src/lib.rs`: comments aside, it must have `mod pricing;` in it, with the semicolon, which is how a module's code goes in a file of its own. A `pub mod pricing { ... }` block in `src/lib.rs` would pass the tests and fail the check.

Until the module exists the tests stop with **E0432** "unresolved import `l7_print_shop::pricing`", "could not find `pricing` in `l7_print_shop`". On the way you will meet:

- **E0583** "file not found for module `pricing`", if the file isn't at `src/pricing.rs`. The help line names the two places it looks.
- **E0425** "cannot find type `Product` in this scope", and **E0433** "cannot find type `Product` in this scope" where a path starts with it, as in `Product::Flyers`: `pricing.rs` doesn't see what `lib.rs` declares. The help offers `use crate::Product;` and `use std::iter::Product;`; only one of them is the shop's.
- **E0433** "cannot find module or crate `fmt` in this scope": `lib.rs`'s `use std::fmt;` stays in `lib.rs`.
- **E0425** "cannot find type `Quote` in this scope" and "cannot find function `quote` in this scope", in the basket code still in `lib.rs`.
- **E0425** "cannot find function `format_pence` in this scope", with the note "function `crate::pricing::format_pence` exists but is inaccessible", or, once you import it, **E0603** "function `format_pence` is private".
- **E0603** "module `pricing` is private", in the tests, if the `mod` line has no `pub`.

<!-- stage: stretch1 -->
The rest of the order code moves out of `src/lib.rs` too, into a module `orders` with two modules inside it, its *children*:

| File | Module | What goes there |
|---|---|---|
| `src/orders.rs` | `crate::orders` | `OrderError` with its `Display` and `Error` impls, and `MAX_COPIES` |
| `src/orders/line.rs` | `crate::orders::line` | `Job`, `parse_line` and `parse_product` |
| `src/orders/basket.rs` | `crate::orders::basket` | `Basket` and the two delivery constants |

`src/lib.rs` keeps `Product`, `quote_order` and its `mod` lines. Nothing else changes: the signatures and the visibility of every item stay as they are. The tests use these paths:

```rust
l7_print_shop::orders::OrderError
l7_print_shop::orders::line::{parse_line, Job}
l7_print_shop::orders::basket::Basket
```

and these methods of `Basket`, which it has already:

```rust
pub fn new() -> Basket
pub fn add(&mut self, job: Job)
pub fn add_line(&mut self, line: &str) -> Result<(), OrderError>
pub fn quotes(&self) -> Vec<Quote>         // a quote for each job, in the order they were added
pub fn delivery_pence(&self) -> u32        // 495, or 0 once the jobs come to £50
pub fn total_pence(&self) -> u32           // the jobs and delivery
```

A module with children is declared the same way at each level: `src/lib.rs` has `pub mod orders;`, and `src/orders.rs` has `pub mod line;`, which the compiler finds in `src/orders/line.rs`, in a folder named after the parent. This stage's check looks at `src/orders.rs`: comments aside, it must have `mod line;` and `mod basket;`. (Older code puts a parent module in `src/orders/mod.rs` instead; that compiles too, but this check reads `src/orders.rs`.)

Code in one module reaches items in another by path, and every path can start one of three ways:

```rust
// src/garden/beds.rs, the module crate::garden::beds
use super::tools::Spade;            // super is the parent, crate::garden: this reaches a sibling
use crate::weather::Forecast;       // crate is the root, wherever this file is
use std::collections::HashMap;      // a crate's name: the standard library, or a dependency

fn dig() -> u32 { super::SEASON_DAYS }   // a path works in code too, without a use line
```

Privacy has a direction. A module can use the private items of every module it's inside, its parent and its parent's parent, so `beds` can use a `const SEASON_DAYS` that `src/garden.rs` declares without `pub`. A parent can't use its children's private items, and nor can a sibling: those need `pub`.

Until `orders` exists the tests stop with **E0433** "cannot find `orders` in `l7_print_shop`" and **E0432** "unresolved import `l7_print_shop::orders`", both with "could not find `orders` in `l7_print_shop`". Moving the code, you will meet the errors from core again, for new names: **E0425** "cannot find type `Job` in this scope", "cannot find function `parse_line` in this scope" and "cannot find value `MAX_COPIES` in this scope", **E0433** "cannot find type `OrderError` in this scope", and **E0433** "cannot find module or crate `fmt` in this scope". Their help lines suggest a `use` with a path from `crate::`; a path through `super::` reaches the same item. Missing `fmt` in `src/orders.rs` also brings **E0277** "`OrderError` doesn't implement `std::fmt::Display`", which goes once the `Display` impl compiles. In `src/lib.rs`, a `use` line nothing needs any more gives **warning: unused import**.

<!-- stage: stretch2 -->
Run `cargo doc --open` again. The docs list everything a caller of the crate can reach, and that should be what the shop's website needs and no more. These are what the tests use, and they stay public:

```rust
l7_print_shop::Product                         // with Product::name
l7_print_shop::quote_order
l7_print_shop::pricing::{quote, Quote}
l7_print_shop::orders::OrderError
l7_print_shop::orders::line::{parse_line, Job}
l7_print_shop::orders::basket::Basket          // with every method it had in the starter
```

Every item and method that was public in the starter is the crate's API, which callers may already use, so it stays public, `Basket`'s methods included. What's in question is anything you made public during core and stretch 1, only so that another module of the crate could use it: that should be visible inside the crate and not outside it. Rust has a visibility for each of those:

```rust
fn pressure() -> u32                 // private: this module and the modules inside it
pub(super) fn humidity() -> u32      // the parent module too, and everything inside the parent
pub(crate) fn dew_point() -> u32     // anywhere in this crate, never outside it
pub fn tomorrow() -> Forecast        // anywhere the module's path reaches
```

Visibility is the same on fields. A struct whose fields aren't `pub` can only be built with a struct literal, `Job { ... }`, inside its own module and the modules inside that; everywhere else, it has to be made by a function the module offers.

That matters for `Job`. The press runs 1 to 5000 copies, and `parse_line` checks that, but `Job`'s fields are public, so any caller can write `Job { product: Product::Flyers, copies: 0 }`, and the basket will quote it. Make the rule impossible to get round from outside `orders::line`. `Job`'s fields become private, and it gains a constructor that checks the rule, and a getter for each field:

```rust
impl Job {
    pub fn new(product: Product, copies: u32) -> Result<Job, OrderError>
    pub fn product(&self) -> Product
    pub fn copies(&self) -> u32
}
```

`new` returns `Err(OrderError::NoCopies)` for 0 copies and `Err(OrderError::TooMany(copies))` for more than 5000, and `parse_line` gives the same answers as `new` for the same product and copies.

```rust
Job::new(Product::Posters, 3)?.copies()     // 3
Job::new(Product::Flyers, 0)                // Err(OrderError::NoCopies)
parse_line("3 posters")                     // the same as Job::new(Product::Posters, 3)
```

The tests can call `new` and the getters, but a test can't tell whether an item or a field is private, because code that uses a private item doesn't compile. So this stage has two checks on the source as well, comments aside: `src/pricing.rs` must use `pub(crate)`, since something in it is shared by the crate and not meant for callers. It asks for `pub(crate)` rather than `pub(super)`: here the two reach just as far, because `pricing`'s parent is the root, but what's meant is "this crate", and `pub(crate)` is what says so. And and `src/orders/line.rs` mustn't have `pub product` or `pub copies`.

Until `new` exists the tests stop with **E0599** "no associated function or constant named `new` found for struct `Job` in the current scope". On the way you may meet:

- **E0616** "field `copies` of struct `Job` is private" (or `product`), in code outside `orders::line` that reads the field. Once there's a method with the same name, the help says "a method `copies` also exists, call it with parentheses".
- **E0603** "function `format_pence` is private", if you take away too much.

<!-- stage: stretch3 -->
Callers who wrote code against the starter used short paths: `l7_print_shop::quote`, `l7_print_shop::Basket`. Since core, those paths have gone, and callers have to know how the files are laid out, which is the crate's business, not theirs. Make the starter's paths work again, while every item stays in the file it's in now:

```rust
use l7_print_shop::{parse_line, quote, Basket, Job, OrderError, Product, Quote};
```

The long paths keep working too: the earlier stages' tests use them.

A `use` declaration is an item, and like any item it's private unless it says otherwise. `use weather::Forecast;` lets the crate root's own code say `Forecast`, and nobody else. `pub use` *re-exports* it: the name becomes part of the module's public face, another path to the same item.

```rust
// src/lib.rs, in the garden crate
pub mod weather;

pub use weather::Forecast;        // callers can write garden::Forecast, and garden::weather::Forecast still works
```

`garden::Forecast` and `garden::weather::Forecast` are one type, not two: a value made through one path has the type the other names. The standard library does this too: `std::collections::HashMap` is a re-export of `std::collections::hash_map::HashMap`.

The tests check that the short paths and the long ones name the same items, so a second `struct Quote` declared in `src/lib.rs` doesn't pass. This stage also has a check on the source: comments aside, `src/lib.rs` must use `pub use`.

Until the names are there, the tests stop with **E0432** "unresolved imports `l7_print_shop::parse_line`, `l7_print_shop::quote`, `l7_print_shop::Job`, `l7_print_shop::Quote`", with "no `Job` in the root" and so on under each one. You may also meet:

- **E0603** "struct `Basket` is private" and "enum `OrderError` is private", with a note that points at a `use` line in your `src/lib.rs`: the names are there, brought in for `quote_order`, but privately.
- **E0364** "`format_pence` is only public within the crate, and cannot be re-exported outside", if you try to re-export something that is `pub(crate)`.

Afterwards, `cargo doc --open` lists the short names in a section of the crate's front page called "Re-exports".
