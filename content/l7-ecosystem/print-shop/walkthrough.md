<!-- stage: core -->
The pricing code moves as it is, and the work is in what each side of the move can see.

```rust
// src/lib.rs
pub mod pricing;

use pricing::{format_pence, quote, Quote};
use std::fmt;

// Product, quote_order, and everything below the pricing banner, as before
```

```rust
// src/pricing.rs
use crate::Product;
use std::fmt;

// Quote, quote, setup_pence, unit_pence, discount_percent and Quote's Display, as before

/// Writes an amount in pence as pounds, such as `£34.50`.
pub fn format_pence(pence: u32) -> String {
    format!("£{}.{:02}", pence / 100, pence % 100)
}
```

`mod pricing;` is a declaration, not an import: it puts a module called `pricing` into the crate's tree, once, and the compiler reads its code from `src/pricing.rs`. Every other file that wants something from it uses a path or a `use` line. A common slip is to write `mod pricing;` again in another file to get at it; that declares a second, different module inside that file's, and the compiler goes looking for `src/orders/basket/pricing.rs`, say, if the line is in `src/orders/basket.rs`. E0583's note says as much: "if there is a `mod pricing` elsewhere in the crate already, import it with `use crate::...` instead".

Each file is its own scope, which is why `pricing.rs` needs its own `use std::fmt;` and its own way to `Product`. In `src/lib.rs`, `use pricing::...` and `use crate::pricing::...` mean the same thing, because `pricing` is declared in the root. In any other file, `pricing` on its own isn't in scope, and a path to it starts from `crate::`.

Only one moved function needs `pub`. `setup_pence`, `unit_pence` and `discount_percent` are only called by `quote`, inside `pricing`, so they stay private, and the basket code can't call them by mistake. `format_pence` is called by the basket too, which is outside `pricing`, so it needs `pub`. That makes it visible to callers of the crate as well, which is more than the basket needed; stretch 2 comes back to it.

A `pub mod pricing { ... }` block in `src/lib.rs` would give the same paths, and pass the tests. Modules declared inline are handy for small groups of items, and for `#[cfg(test)] mod tests`, but the point here was to get the code out of the file.

<!-- stage: stretch1 -->
Three files, and each one's `use` lines say where its neighbours are.

```rust
// src/orders.rs
pub mod basket;
pub mod line;

use std::fmt;

/// The most copies the press can run in one job.
const MAX_COPIES: u32 = 5000;

// OrderError, its Display and its Error impl, as before
```

```rust
// src/orders/line.rs
use super::{OrderError, MAX_COPIES};
use crate::Product;

// Job, parse_line and parse_product, as before
```

```rust
// src/orders/basket.rs
use super::line::{parse_line, Job};
use super::OrderError;
use crate::pricing::{format_pence, quote, Quote};

// the delivery constants and Basket, as before
```

```rust
// src/lib.rs
pub mod orders;
pub mod pricing;

use orders::basket::Basket;
use orders::OrderError;
```

`MAX_COPIES` has no `pub`, and `line.rs` uses it anyway. A private item is visible in its own module and every module inside it, so a parent's private items are open to its children. It doesn't work the other way: if `MAX_COPIES` had gone into `line.rs`, the `Display` impl in `orders.rs` would need it to be `pub`, and would get E0603 "constant `MAX_COPIES` is private" until it was.

`super::` and `crate::` reach the same items, and choosing between them is about what might move later. `super::line` in `basket.rs` says "my sibling", which stays true if the whole `orders` folder moves somewhere else in the crate. `crate::pricing` says where pricing is from the top, which stays true if `basket.rs` moves on its own. The compiler's help suggests `crate::` paths for the crate's own items, because they're right from anywhere.

`basket.rs` names `parse_line` and `Job` once, at the top, and the body keeps its short names. A path in the code, such as `super::line::parse_line(line)`, works without a `use` line, and suits a name used once.

`src/orders/mod.rs` in place of `src/orders.rs` compiles to the same crate; it's the layout from before the 2018 edition, and it leaves a folder full of files called `mod.rs`. The check reads `src/orders.rs`, so it asks for the newer layout.

<!-- stage: stretch2 -->
One word in `pricing.rs`, and a constructor in `line.rs`.

```rust
// src/pricing.rs
/// Writes an amount in pence as pounds, such as `£34.50`.
pub(crate) fn format_pence(pence: u32) -> String {
    format!("£{}.{:02}", pence / 100, pence % 100)
}
```

```rust
// src/orders/line.rs
/// One job: a number of copies of one product, from 1 to 5000.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Job {
    product: Product,
    copies: u32,
}

impl Job {
    /// A job for `copies` of `product`, as long as the press can run it:
    /// at least one copy, and no more than 5000.
    pub fn new(product: Product, copies: u32) -> Result<Job, OrderError> {
        if copies == 0 {
            return Err(OrderError::NoCopies);
        }
        if copies > MAX_COPIES {
            return Err(OrderError::TooMany(copies));
        }
        Ok(Job { product, copies })
    }

    pub fn product(&self) -> Product {
        self.product
    }

    pub fn copies(&self) -> u32 {
        self.copies
    }
}

// parse_line ends with Job::new(product, copies), and basket.rs calls job.product() and job.copies()
```

`format_pence` is the one item that the moves in core and stretch 1 made `pub` only so the crate could share it. Everything else that's public, `Basket`'s methods included, was public in the starter, so callers may already use it, and it stays. Private would break the basket, and `pub` lists it in the crate's docs as something callers can rely on, which makes changing it later a breaking change. `pub(crate)` says exactly what's meant. `pub(super)` would compile and behave the same, since `pricing`'s parent is the root, but the stage's check asks for `pub(crate)`, because `pub(super)` says "my parent", which would stop reaching `orders::basket` if `pricing` moved deeper, while the helper is meant for the whole crate.

There's another way to share a helper that the check doesn't accept: a private `fn format_pence` in `src/lib.rs`. The root is inside nothing and everything is inside the root, so the root's private items are visible to the whole crate. It works, and it puts a money helper among the crate's declarations.

With `Job`'s fields private, the only way to get a `Job` outside `orders::line` is through `new` or `parse_line`, and both go through the rule. Inside `line.rs`, a struct literal still compiles, so `parse_line` could skip `new` and the compiler wouldn't object: privacy draws its line around a module, not a function. Keeping the rule in `new` and calling it from `parse_line` is what makes it one rule.

`Quote` keeps its public fields. Nothing in the crate takes a `Quote` back and relies on it, so there's no rule for a caller to break; a caller who changes a quote's total only fools themselves.

<!-- stage: stretch3 -->
The `use` lines in `src/lib.rs` become public, and the rest of the starter's names join them.

```rust
// src/lib.rs
pub mod orders;
pub mod pricing;

pub use orders::basket::Basket;
pub use orders::line::{parse_line, Job};
pub use orders::OrderError;
pub use pricing::{quote, Quote};
```

`quote_order` still says `Basket` and `OrderError`, because a `pub use` brings the name into the root for its own code as well as re-exporting it.

Callers now have two paths to each item, and both name it. `l7_print_shop::Quote` isn't a copy or an alias of `l7_print_shop::pricing::Quote`: it is that struct, which is what the tests check with a long-path type on a short-path value. This is how a crate's public face and its files come apart. The files are arranged for the people who work on the crate; the paths callers use are chosen for them, and `pub use` lets each change without the other.

Here the modules stay `pub`, because the earlier stages' tests use the long paths. A crate that wanted only the short paths would declare its modules without `pub` and re-export what callers need. `cargo doc` then shows `Quote` and `quote` on the crate's front page as if they were declared there; re-exports from public modules, as here, go in its "Re-exports" section.

A re-export can't make anything more visible than it already is: E0364 refuses to re-export `format_pence`, which is `pub(crate)`. A glob, `pub use pricing::*;`, re-exports everything public in `pricing` and passes the tests, but then anything made `pub` in `pricing` later joins the crate's public face without anyone deciding it should. Naming each item keeps the public surface a decision.
