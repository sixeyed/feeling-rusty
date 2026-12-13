Spindle is a cycle courier firm in Corrick, and its route planner is a small Rust library: points on the city grid, the distance between two of them, and a rider's run of stops from the depot. The geometry lives in `src/geo.rs`, inside the planner, but the dispatch team want it for their journey-time crate and have no use for the rest. This challenge gives the geometry a crate of its own, in a cargo workspace beside the planner, then shares settings across the two, makes serde support something a caller asks for, and finishes with the rule every feature has to follow.

The `eta/` folder is the dispatch team's crate. Nothing builds it until stretch 3, so leave it alone until then.

<!-- stage: core -->
A *workspace* is a set of packages that cargo manages together: one `Cargo.lock` for all of them, one `target/` folder, and commands that can run across every member. The packages in it are its *members*. Add a `[workspace]` table to a `Cargo.toml` that already has a `[package]`, and that package becomes the *root package* of a workspace, with the other members in folders below it. Here is the shape, for a bakery whose ovens have a crate of their own:

```toml
# Cargo.toml, at the top
[package]
name = "bakery"
version = "0.1.0"
edition = "2021"

[workspace]
members = ["crates/ovens"]

[dependencies]
ovens = { path = "crates/ovens" }
```

```toml
# crates/ovens/Cargo.toml
[package]
name = "ovens"
version = "0.1.0"
edition = "2021"
```

`members` lists the folders that hold the members' `Cargo.toml` files. The `path` dependency is what lets the bakery's code `use ovens::...`: being in the same workspace doesn't make one member a dependency of another.

Move the geometry into a member crate called `geo`, in `crates/geo`:

- Create `crates/geo/Cargo.toml` and `crates/geo/src/lib.rs`, with "New file" in the page's file list (it takes a path from the challenge folder and makes the folders for you) or in your own editor.
- Copy everything in `src/geo.rs` to `crates/geo/src/lib.rs`, including its unit tests.
- In `crates/geo/Cargo.toml`, name the package `geo`, at version `0.1.0` and edition `2021`. It needs serde, as the planner does, since `Point` derives `Serialize` and `Deserialize`. The `no-rounding` feature belongs to the geometry too, so move it from the planner's `[features]` to geo's (no test checks this, but stretch 3 needs it).
- In the planner's `Cargo.toml`, add a `[workspace]` table with `crates/geo` as a member, and a path dependency on it.
- In `src/lib.rs`, take out `pub mod geo;`. The line `use geo::{distance, Point};` stays as it is: with no module called `geo` any more, the name means the crate. Then delete `src/geo.rs`. The page can't delete a file, but once `pub mod geo;` has gone nothing reads it, so the file can stay, or be deleted in your own editor or a terminal.

The planner's `[lints]` table stays where it is for now; stretch 1 comes back to it.

The tests start with `use geo::{distance, Point};` and `use l8_route_planner::{Route, Stop, DEPOT};`. A file in `tests/` is a crate of its own, so `geo` at the start of a path there can only mean a crate the package depends on; a module inside the planner would have to be `l8_route_planner::geo`. Two tests read the manifests, through a helper in `tests/common/mod.rs` that understands just enough TOML for the job: the planner's `Cargo.toml` must have a `[workspace]` table, and `crates/geo/Cargo.toml` must name its package `geo`.

On the way you may meet:

- error[E0432]: unresolved import `geo`, in the tests, with "help: a similar path exists" offering `l8_route_planner::geo::{distance, Point}`. That's the starter: there's no `geo` crate yet. Leave the tests as they are.
- "manifest is missing either a `[package]` or a `[workspace]`", under "failed to load manifest for workspace member", when `crates/geo/Cargo.toml` is still empty.
- error[E0432]: unresolved import `serde`, "use of unresolved module or unlinked crate `serde`", in `crates/geo/src/lib.rs`: geo's own manifest has to list serde. Each package lists its own dependencies.
- error[E0308]: mismatched types, in the tests: "expected `geo::Point`, found `l8_route_planner::geo::Point`", with the note "`l8_route_planner::geo::Point` and `geo::Point` have similar names, but are actually distinct types". The dependency is in, but the planner still has its own `geo` module, so there are two `Point`s, and the planner's `DEPOT`, `Stop` and `Route` use the old one. Taking out `pub mod geo;` ends it.
- error[E0583]: file not found for module `geo`, at `pub mod geo;`, if `src/geo.rs` goes before that line does.
- warning: unexpected `cfg` condition value: `no-rounding`, at the `cfg!` in geo's `distance`, with "note: no expected values for `feature`" and "help: consider adding `no-rounding` as a feature in `Cargo.toml`": the feature hasn't moved to geo's manifest yet. Left like that, it comes back in stretch 3 as the error "package `eta` depends on `geo` with feature `no-rounding` but `geo` does not have that feature".

<!-- stage: stretch1 -->
The two manifests now say some of the same things: the version, the edition, serde, and (once geo has them) the house rules. Two copies drift apart. A workspace can hold the shared values in the root manifest, in three tables, and a member takes each value by saying `workspace = true` for it. The bakery again:

```toml
# Cargo.toml, at the top
[workspace.package]
version = "1.4.0"
edition = "2021"

[workspace.dependencies]
chrono = { version = "0.4", default-features = false }

[workspace.lints.rust]
unsafe_code = "forbid"
```

```toml
# crates/ovens/Cargo.toml
[package]
name = "ovens"
version.workspace = true
edition.workspace = true

[dependencies]
chrono = { workspace = true }

[lints]
workspace = true
```

`version.workspace = true` is a dotted key, the same as `version = { workspace = true }`; use either. Only some `[package]` keys can come from the workspace: `version`, `edition`, `authors`, `description`, `license`, `rust-version` and a few more. `name` can't, since each package has its own.

The planner is going to version 0.2.0. Set things once:

- In the root `Cargo.toml`, add `[workspace.package]` with `version = "0.2.0"` and `edition = "2021"`, and have both packages, the planner and geo, take their `version` and `edition` from it.
- Add serde to `[workspace.dependencies]`, with its `derive` feature, and have both packages take it from there.
- Move the planner's `[lints.rust]` and `[lints.clippy]` tables to `[workspace.lints.rust]` and `[workspace.lints.clippy]`, and give both packages a `[lints]` table with `workspace = true`.

The planner's dev-dependencies can come from the workspace too if you like; no test checks them.

From the workspace root, cargo works on the root package unless you ask for more: `cargo test` runs the planner's tests, `cargo test -p geo` runs geo's unit tests, the ones you moved in the core, and `cargo test --workspace` runs every member's.

The tests read the manifests again, and accept the spellings above: a dotted key, an inline table, or a table of its own such as `[package.version]`. One checks the behaviour too: `env!("CARGO_PKG_VERSION")`, in the planner's tests, must be `"0.2.0"`.

On the way you may meet:

- "error inheriting `version` from workspace root manifest's `workspace.package.version`", caused by "`workspace.package.version` was not defined": a member asked for a value the workspace doesn't set. serde's version of this says "`dependency.serde` was not found in `workspace.dependencies`".
- "cannot override `workspace.lints` in `lints`, either remove the overrides or `lints.workspace = true` and manually specify the lints": a package can't have `workspace = true` and lints of its own.
- warning: missing `[lints]` to inherit `[workspace.lints]`: cargo's own lint, `cargo::missing_lints_inheritance`, for a member that doesn't say whether it follows the house rules.

<!-- stage: stretch2 -->
Not everyone who uses `geo` wants serde, but every crate that depends on it builds serde and its derive macros all the same. A *feature* lets a caller ask for it. Three pieces make one, shown here for a bakery crate that can tell you when a loaf was baked, with chrono's dates, for callers who want that:

```toml
[dependencies]
chrono = { version = "0.4", optional = true }

[features]
dates = ["dep:chrono"]
```

```rust
#[cfg_attr(feature = "dates", derive(PartialOrd))]
pub struct Loaf { /* ... */ }

#[cfg(feature = "dates")]
pub fn baked_on(loaf: &Loaf) -> chrono::NaiveDate { /* ... */ }
```

An *optional* dependency isn't built unless a feature asks for it, and `"dep:chrono"` in a feature's list is how one does. `#[cfg(feature = "dates")]` keeps an item only when the feature is on, and `#[cfg_attr(feature = "dates", derive(...))]` adds the attribute after the comma only when it is.

Make serde optional in both packages:

- In geo: serde becomes `optional = true` in `[dependencies]` (still `workspace = true`), a feature `serde = ["dep:serde"]` turns it on, and `Point` derives `serde::Serialize` and `serde::Deserialize` only with that feature.
- In the planner: the same for `Stop` and `Route`, with a feature `serde` of its own. A `Stop` holds a `Point`, so the planner's feature has to turn on geo's too. A feature can do that: `"geo/serde"` in its list turns on geo's `serde` feature.

`[workspace.dependencies]` can't say `optional`; each member says it where it uses the dependency. Write each feature with `dep:serde` in its list. The tests can't tell that from the feature cargo makes by itself for an optional dependency, so the `dep:` part isn't checked; the walkthrough says why it's worth having.

This stage's tests run twice, as two rows in the runner. `tests/stretch2.rs` runs with the default features and checks that serde is off. It reads both manifests for `optional = true` on serde (inline, dotted or in a `[dependencies.serde]` table), and `serialisable!(Point)`, from `tests/probe/mod.rs`, is `true` when the type implements `Serialize` in this build and `false` when it doesn't, without failing to compile either way. `tests/stretch2_serde.rs` runs with `--features serde` and sends points and routes through JSON with serde_json. It starts with `#![cfg(feature = "serde")]`, so without the feature it builds to an empty test binary rather than failing to compile. To run it yourself: `cargo test --test stretch2_serde --features serde`. (`--all-features` turns serde on, so `tests/stretch2.rs` fails under it, as it should.)

On the way you may meet:

- error: the package 'l8-route-planner' does not contain this feature: serde
- error[E0432]: unresolved import `serde`, "use of unresolved module or unlinked crate `serde`", at a `use serde::...` line in a build without the feature, with rustc's help to `cargo add serde`. serde is already there, just switched off: the `use` has to go, and the derives name `serde::Serialize` in full.
- "feature `serde` includes `dep:serde`, but `serde` is not an optional dependency"
- "serde is optional, but workspace dependencies cannot be optional", for `optional = true` in `[workspace.dependencies]`.
- error[E0277]: the trait bound `Point: serde::Serialize` is not satisfied, in the planner's derive, with the note "for types from other crates check whether the crate offers a `serde` feature flag": the planner's serde feature doesn't turn on geo's.
- warning: unexpected `cfg` condition value: `serde`, with "help: consider adding `serde` as a feature in `Cargo.toml`": a `cfg` names a feature the package doesn't have.

<!-- stage: stretch3 -->
Now the dispatch team's crate joins. `eta::minutes(from: Point, to: Point) -> u32` is the whole minutes a rider takes from one point to another, rounded up, and it needs the exact distance, so its manifest asks geo for `no-rounding`. The planner offers it to callers who want journey times:

- Add eta to the planner as an optional dependency, `path = "eta"`, with a feature `eta` that turns it on.
- In `src/lib.rs`, re-export it for that feature only: `#[cfg(feature = "eta")]` above `pub use eta::minutes;`.

A path dependency in the workspace's folder becomes a member without being listed in `members`, so eta is now part of the workspace, and cargo warns that it has no `[lints]`; give it one with `workspace = true` (not checked).

Run `cargo test --test stretch3_eta --features eta`. The planner never asked for `no-rounding`, but its distances have stopped rounding. Cargo builds `geo` once for the whole build, with every feature anything in that build asked for, so the feature eta wanted reached the planner too. That's *feature unification*, and it's why a feature may only add: whatever one crate turns on, every crate in the same build gets.

Fix it with a feature that adds:

- In geo, replace `no-rounding` with a feature called `precise`. `distance` always rounds, and `precise` adds a function: `pub fn exact_distance(from: Point, to: Point) -> f64`, the distance not rounded.
- In eta, ask geo for `precise` in place of `no-rounding`, and call `exact_distance`.

Change both manifests before you build. Once eta is a member, cargo works out the lock file as if every feature of every member were on, so if geo drops `no-rounding` while eta still asks for it, every build stops, the default one too: "package `eta` depends on `geo` with feature `no-rounding` but `geo` does not have that feature", with "help: available features: precise, serde".

`tests/stretch3.rs` runs with the default features: it checks that the planner rounds and that the `eta` feature is off, and it reads the manifests: eta is an optional dependency of the planner, geo has a `precise` feature and no `no-rounding`, and eta's dependency on geo lists `precise` (eta's manifest can be in `eta/` or, if you'd rather move it, `crates/eta/`). `tests/stretch3_eta.rs` runs with `--features eta` and checks that `minutes` uses the exact distance while the planner and `geo::distance` still round.

What `precise` adds isn't checked: no test can call `exact_distance`, since the default build doesn't turn `precise` on, and a test that called it with eta on would stop the eta row building before it showed you the rounding go. So an empty `precise`, with eta working out the distance itself, would pass; the feature is meant to carry `exact_distance`.

`cargo test --features eta` runs every test file with eta on, so `tests/stretch3.rs` fails under it, as it should; `--all-features` fails `tests/stretch2.rs` as well. The runner runs each file with its own features.
