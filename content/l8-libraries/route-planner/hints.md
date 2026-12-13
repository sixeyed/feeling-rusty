<!-- stage: core -->
Two files make a crate: a manifest that names the package, and a library root. Then think about how the planner gets to see that crate: sitting in the same folder isn't enough.

---

A `[workspace]` table with `members` turns the planner's package into a root package, and a dependency with `path = "..."` points at a crate on disk rather than on crates.io. The brief's bakery shows both.

---

`crates/geo/Cargo.toml` takes a `[package]`, then the two tables the geometry needs from the planner's manifest; `crates/geo/src/lib.rs` is `src/geo.rs` as it stands. In the planner's `Cargo.toml` the workspace table and the dependency are one short entry each, and in `src/lib.rs` the only change is a line that goes.

<!-- stage: stretch1 -->
Look at the two manifests side by side and mark every line that says the same thing in both. Each one belongs in the root, once.

---

`[workspace.package]` holds shared `[package]` keys, `[workspace.dependencies]` shared dependencies, and `[workspace.lints]` the shared lint tables, and a member takes each one with `workspace = true`: as a dotted key such as `version.workspace = true`, or inside the dependency's inline table.

---

The root manifest gains three tables, one of them the `[lints.*]` tables moved and renamed, and its own `[package]`, `[dependencies]` and `[lints]` then point back at them, as geo's do. The version number is written in one place only, and that's the place to change it.

<!-- stage: stretch2 -->
serde has to become something a caller turns on. Ask what has to change in a crate's manifest for a dependency not to be built at all, and then what the code that uses it has to do when it isn't.

---

`optional = true` on the dependency, a feature that lists `dep:serde`, and `#[cfg_attr(feature = "serde", ...)]` on each type that derives. A feature's list can also name another crate's feature, as `crate/feature`.

---

In each manifest, serde's dependency gains one key and `[features]` gains one entry. In each `lib.rs`, the derive attribute splits in two: the std traits stay in a plain `derive`, and serde's two move under `cfg_attr`, written as full paths since there's no `use serde` any more. The planner's feature lists two things, because a `Route` can't be serialised unless its points can.

<!-- stage: stretch3 -->
Bring eta in first and watch what happens to the planner's rounding when it's in the build. Which crate asked for that, and who got it?

---

Cargo builds a dependency once per build with the union of every feature asked for, so a feature has to leave everything it didn't add working as before. `#[cfg(feature = "precise")]` on a new item is how a feature adds.

---

The planner's manifest gains an optional dependency and a feature, and `src/lib.rs` a re-export under `cfg`. In geo, `distance` loses its `cfg!` branch, and the unrounded value it used to return under `no-rounding` becomes the body of a new function that only exists with `precise`. In eta, the manifest and `minutes` each change one name.
