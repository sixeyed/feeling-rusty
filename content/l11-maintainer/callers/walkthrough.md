<!-- stage: core -->
The field breaks three places: `hourline-cli`'s `options`, which builds a whole `Filter`; billsmith's `for_client`, which does the same (E0063); and weekboard's `caption`, which takes one apart with a pattern naming every field (E0027). `hourline-cli` is ours and could be brought along. The other two can't, and they are only the two we know about.

The Cargo Book's semver chapter calls this "Major: adding a public field when no private field exists": "When a public field is added to a struct that has all public fields, this will break any code that attempts to construct it with a struct literal." Making the new field private doesn't help: "Major: adding a private struct field when all current fields are public". Its first mitigation is blunt: "Do not add new fields to all-public field structs." weekboard's `..filter.clone()` survives a new field, which is why the pattern in `caption` is the one that breaks there.

So the state can't live in `Filter`, and doesn't need to. `without_tag` is a new method, "Minor: adding new public items", and it can choose the entries itself:

```rust
/// A timesheet of the entries that aren't tagged `name`, which may be
/// written with or without its `#`. Goes after a filter, as in
/// `sheet.filter(&filter).without_tag("unbilled")`.
pub fn without_tag(&self, name: &str) -> Timesheet {
    let name = name.trim_start_matches('#');
    let entries = self
        .entries
        .iter()
        .filter(|entry| !entry.has_tag(name))
        .cloned()
        .collect();
    Timesheet::from_entries(entries)
}
```

Other bodies are as good: a private rule type that implements `Select`, passed to `self.select`, or a loop. The tests only see what comes back.

Strictly, the chapter files a new method on an existing type under "Possibly-breaking change: adding any inherent items", because a caller's own trait might have a method of the same name with a different signature. That's rare enough that projects treat it as minor, as Shipping rates did.

`cargo semver-checks` has a lint for the field, `constructible_struct_adds_field`, whose definition marks it as needing a major release. That comes from its source, not from a run: the tool isn't installed here.

<!-- stage: stretch1 -->
Both of the chapter's fixes break today's callers when they're applied to `Filter`. `#[non_exhaustive]` is "Major: adding non_exhaustive to an existing enum, variant, or struct with no private fields": such structs "cannot be constructed using struct literal syntax, including functional update syntax", so billsmith's literal and weekboard's `..filter.clone()` both stop (E0639), and weekboard's pattern needs a `..` (E0638). Making `Filter`'s fields private takes them away from all three places that name them (E0451), as removing them would. The chapter's advice is to do it "when first introducing" a type, and `Filter` was introduced without it. The Reference says why nothing inside `hourline-core` minds: "Within the defining crate, non_exhaustive has no effect." `hourline-cli` is ours but another crate, so it breaks like the callers (E0639 in `options`); the difference is that we could bring it along.

So the new type is extensible from birth, and `Filter` stays for the code that uses it:

```rust
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
    /// The conditions a `Filter` can hold.
    filter: Filter,
    /// Tags to leave out, each written without its `#`.
    without_tags: Vec<String>,
}

impl Selection {
    pub fn new() -> Selection {
        Selection::default()
    }

    pub fn within(mut self, range: DateRange) -> Selection {
        self.filter = self.filter.within(range);
        self
    }

    // `project` and `tag` in the same way.

    pub fn without_tag(mut self, name: &str) -> Selection {
        self.without_tags
            .push(name.trim_start_matches('#').to_string());
        self
    }

    pub fn matches(&self, entry: &Entry) -> bool {
        self.filter.matches(entry) && !self.without_tags.iter().any(|tag| entry.has_tag(tag))
    }
}

impl From<Filter> for Selection {
    fn from(filter: Filter) -> Selection {
        Selection { filter, without_tags: Vec::new() }
    }
}

impl Select for Selection {
    fn selects(&self, entry: &Entry) -> bool {
        self.matches(entry)
    }
}
```

The next option is a private field and a method: "Minor: adding or removing private fields when at least one already exists". `#[non_exhaustive]` with `pub` fields passes the test too, and lets callers read the fields; private fields keep the representation yours to change, which is why the solution uses them. Holding a `Filter` inside is a choice: separate fields work as well.

A `Vec` for the left-out tags makes a second `without_tag` add to the first. An `Option` would quietly forget it.

`Filter` could be deprecated in favour of `Selection` later, and removed in 0.5.0. That's the same pattern as the next stage.

<!-- stage: stretch2 -->
```rust
/// From the earliest entry's date to the latest's, or `None` when there
/// are no entries.
pub fn date_range(&self) -> Option<DateRange> {
    let first = self.entries.iter().map(|entry| entry.date).min()?;
    let last = self.entries.iter().map(|entry| entry.date).max()?;
    DateRange::new(first, last)
}

/// The old name of [`date_range`](Timesheet::date_range), which reads as
/// if it gave the dates themselves, as [`DateRange::dates`] does.
#[deprecated(
    since = "0.4.1",
    note = "renamed to `date_range`, since it gives a range, not the dates in it"
)]
pub fn dates(&self) -> Option<DateRange> {
    self.date_range()
}
```

Removing `dates` would be "Major: renaming/moving/removing any public items", and the chapter's mitigation is this: "Mark items to be removed as deprecated, and then remove them at a later date in a SemVer-breaking release." Deprecating is "Minor: introducing new lints". The Reference says rustc "does not currently interpret" `since`; it's for people, and rustdoc shows it with the note.

Then our own caller: `Report::build` in `hourline-report` moves to `date_range`, and so do the unit tests in `sheet.rs`. `#[allow(deprecated)]` would silence clippy, and leave our code on a name we've told everyone else to leave.

**What a deprecation does downstream.** It's a warning, and the callers here show it and build. A crate that denies warnings is different. Added to the top of `kitchen`, `#![deny(warnings)]` turns the same warning into this, and the build fails:

```
error: use of deprecated method `kettle::Kettle::heat`: renamed to `boil`
...
  = note: `#[deny(deprecated)]` implied by `#[deny(warnings)]`
```

So does `RUSTFLAGS="-D warnings"` in a downstream CI, and so does our own clippy command on our crates. The chapter warns about it: "it may be possible for this to technically cause a project to fail if they have explicitly denied the warning, and the updated crate is a direct dependency", and suggests that such projects add "-Adeprecated". Only direct dependencies matter, it explains, since "Cargo uses --cap-lints to suppress all lints in dependencies": an application using billsmith from the registry never sees billsmith's warnings. That's why denying warnings belongs in CI, where a new lint stops your build and not your users', and why the callers here aren't workspace members.

`cargo semver-checks` has a lint for this too, `type_method_marked_deprecated`, which its definition files as needing a minor release (described from its source, not run).

<!-- stage: stretch3 -->
```text
TRAIT.txt      major
VARIANT.txt    major
PARAMETER.txt  minor
FEATURE.txt    minor
```

**1: major.** "Major: adding a non-defaulted trait item": "This will break any implementors of the trait." billsmith's `Billable` stops with ``error[E0046]: not all trait items implemented, missing: `describe` ``. A default body would make it "Possibly-breaking: adding a defaulted trait item"; a sealed trait, as in Shipping rates, would have no outside implementors.

**2: major.** "Major: adding new enum variants (without non_exhaustive)". billsmith's `billed` stops with ``error[E0004]: non-exhaustive patterns: `Logged::Running { .. }` not covered``.

**3: minor.** "Minor: generalizing a function to use generics (supporting original type)", allowed because "all existing uses are instantiations of the new signature". billsmith passes a `Vec<Entry>` and builds. The section's caveat: "Introducing generics in this way can potentially create type inference failures. These are usually rare, and may be acceptable breakage for some projects". You met one in `sheet.rs`, where an unannotated `collect()` passed to `from_entries` no longer knew its type (E0283). A caller who wrote the same would add `Vec<Entry>` too, which the chapter accepts.

**4: minor.** "Minor: adding a new Cargo feature": "It is usually safe to add new Cargo features." This one only adds a function ("Minor: adding new public items"). Had it moved something that exists today behind the feature, a caller with `default-features = false` would lose it, and the chapter's first section counts "any sort of cfg attribute which can change which items or behavior is available" as removing it.

**What `cargo semver-checks` would say.** Described from its README and lint definitions, not run. It compares rustdoc's view of the crate with a baseline, by default its last release on crates.io (`--baseline-rev` takes a git revision instead). Proposals 1 and 2 match `trait_method_added` and `enum_variant_added`, both filed as major. Proposal 3 matches nothing: its lint on a method's generic parameters says "Ignore generic type parameters introduced by `impl Trait`", and its README lists "breaking type changes, for example in the type of a field or function parameter" among what it doesn't catch yet. Proposal 4 matches nothing: its deny-level feature lints are about features removed or no longer on by default. Silence isn't proof.
