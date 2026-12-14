<!-- stage: core -->
The geometry gets a manifest of its own, with the two things it took from the planner's: serde, and the `no-rounding` feature.

```toml
# crates/geo/Cargo.toml
[package]
name = "geo"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1", features = ["derive"] }

[features]
# Distances without the rounding, for callers who need them exact.
no-rounding = []
```

The planner's manifest gains a workspace and a dependency, and loses its `[features]`:

```toml
[workspace]
members = ["crates/geo"]

[dependencies]
geo = { path = "crates/geo" }
serde = { version = "1", features = ["derive"] }
```

`src/lib.rs` loses `pub mod geo;` and nothing else. `use geo::{distance, Point};` meant the module before and means the crate now, because since the 2018 edition the first name in a `use` path can be a crate or an item in scope.

A workspace and a dependency are two separate things, and the core needs both. `members` makes geo part of the workspace: one `Cargo.lock` at the root, one `target/` folder, and `-p geo` to reach it. The path dependency is what lets the planner use it. In fact cargo makes any path dependency inside the workspace's folder a member without being told, so `[workspace]` with no `members` would do here, but listing it says what you meant. Many workspaces go further and list `members = ["crates/*"]`, so a new crate in that folder joins by itself.

A `mod geo` would have kept every distance working, but the tests are a crate of their own, and to them `geo` at the start of a path is a crate the package depends on. A path dependency on its own, without `[workspace]`, also builds, which is why one test reads the manifest.

Commands run from the root work on the root package unless you say otherwise: `cargo test` runs the planner's tests, not geo's. `cargo clippy` from the root still lints geo's library, because it's a member being built, but not geo's unit tests; `cargo clippy -p geo --all-targets` does those. `cargo fmt` formats every member.

A workspace with no `[package]` at the top, only `[workspace]`, is a *virtual* workspace: common when no crate is the main one, and then commands from the root run on every member.

<!-- stage: stretch1 -->
The root holds each shared value once:

```toml
[workspace]
members = ["crates/geo"]

[workspace.package]
version = "0.2.0"
edition = "2021"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }

[workspace.lints.rust]
missing_docs = "warn"
unsafe_code = "forbid"

[workspace.lints.clippy]
dbg_macro = "warn"
todo = "warn"

[package]
name = "l8-route-planner"
version.workspace = true
edition.workspace = true

[dependencies]
geo = { path = "crates/geo" }
serde.workspace = true

[lints]
workspace = true
```

and geo points at it the same way:

```toml
[package]
name = "geo"
version.workspace = true
edition.workspace = true

[dependencies]
serde = { workspace = true }

[lints]
workspace = true
```

The point is drift. With the version in two files, a release that bumps one and forgets the other ships two crates that claim to be different releases of the same code. Now `0.2.0` is written once, and `env!("CARGO_PKG_VERSION")` reads `0.2.0` in either crate, because cargo fills in the inherited value before it builds anything.

A member can add to an inherited dependency: `serde = { workspace = true, features = ["rc"] }` adds `rc` to the features the workspace gave it. What `[workspace.dependencies]` can't say is `optional`, which matters in the next stage.

`[lints] workspace = true` is all or nothing. A member that wants one rule of its own can't mix it with the workspace's: cargo stops with "cannot override `workspace.lints` in `lints`". The answer is usually a `#[expect]` on the one item, with a reason, as Pet hotel did.

The tests read the manifests here, because nothing at run time can tell an inherited `0.2.0` from a copied one; inheritance only shows on the day someone changes it. That's the trade in this stage: the check is on the text, and it accepts every way TOML lets you write the same key.

<!-- stage: stretch2 -->
geo's manifest and type:

```toml
[dependencies]
serde = { workspace = true, optional = true }

[features]
serde = ["dep:serde"]
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Point {
    pub east: i32,
    pub north: i32,
}
```

The planner's feature does the same for its own serde, and passes the request on to geo:

```toml
[dependencies]
geo = { path = "crates/geo" }
serde = { workspace = true, optional = true }

[features]
serde = ["dep:serde", "geo/serde"]
```

That forwarding is the part that's easy to miss. Features belong to the package that defines them, so `--features serde` on the planner turns on the planner's `serde` and nothing else. Without `"geo/serde"`, `Route` asks for `Point: Serialize` and the compiler points at the derive.

An optional dependency gets a feature of its own name for free, so `serde = { optional = true }` alone would give geo a `serde` feature. Writing `dep:serde` anywhere in `[features]` switches that implicit feature off, which matters when the dependency's name isn't the name you'd want on the public feature, or when one feature turns on several crates. Here the names match, and the explicit line says it on purpose.

Had geo been an optional dependency, `"geo/serde"` would have turned geo itself on as well, which is rarely what you want; `"geo?/serde"` turns on geo's serde only if something else has turned on geo.

The `#![cfg(feature = "serde")]` at the top of `tests/stretch2_serde.rs` matters for clippy and for `cargo test` with no features: without the feature the file compiles to nothing rather than failing on `Serialize` impls that aren't there.

This change isn't free for geo's users. Anyone who relied on `Point: Serialize` before must now ask for the feature, and the Cargo Book lists moving existing public code behind a feature among the changes that shouldn't go in a minor release. For a crate at 0.2.0, a real release would have been 0.3.0.

<!-- stage: stretch3 -->
geo's feature adds a function and changes nothing else:

```toml
[features]
serde = ["dep:serde"]
# exact_distance, for callers who need a distance that isn't rounded.
precise = []
```

```rust
pub fn distance(from: Point, to: Point) -> f64 {
    (exact(from, to) / 10.0).round() * 10.0
}

#[cfg(feature = "precise")]
pub fn exact_distance(from: Point, to: Point) -> f64 {
    exact(from, to)
}
```

eta asks for it with `features = ["precise"]` and calls `exact_distance`, and the planner's manifest has `eta = { path = "eta", optional = true }` with `eta = ["dep:eta"]`.

`no-rounding` broke the planner because cargo builds geo once per build, with the union of every feature asked of it. With `--features eta`, eta asked for `no-rounding`, and the planner's `distance` was the same compiled function as eta's. `cargo tree -e features -i geo --features eta` shows it: geo's `no-rounding` feature, enabled by eta. It happens across members too. `cargo test --workspace` builds the planner, geo and eta together and unifies their requests, so geo's own unit tests fail there under `no-rounding` while `cargo test -p geo` passes.

The resolver version doesn't change this. The 2021 edition's default, resolver 2, stops unifying in a few places: features asked for by build-dependencies and proc-macros, by dev-dependencies when nothing being built needs them, and by dependencies for another platform. A normal dependency shared by two crates in one build is unified under either resolver, as setting `resolver = "1"` here shows.

With `precise`, unification is harmless: the planner gets `exact_distance` too and never calls it. That's the rule from the Cargo Book: enabling a feature shouldn't disable anything, and it should usually be safe to enable any combination of features. Where you want "less", invert the name, so the feature adds the "more": a `std` feature rather than `no_std`, `precise` rather than `no-rounding`.
