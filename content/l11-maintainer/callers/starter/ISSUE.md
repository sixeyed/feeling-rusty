# Leave out entries with a tag #160

**Open** · opened on 2026-11-23 by **ovarga** · labels: `enhancement`, `core`, `help wanted` · assigned to you

---

**ovarga** commented on 2026-11-23

I build invoices with `hourline-core` in [billsmith](https://git.example.org/ovarga/billsmith). People tag the time they don't charge for, such as a call that ran over, with `#unbilled`, and billsmith has to leave it off.

`Filter` can keep the entries with a tag, but it can't leave them out. billsmith has its own `Select` rule for it (`Billable`), and I'd guess everyone who does invoicing has written the same thing. Could `Filter` get a `without_tag` field next to `tag`?

```rust
let filter = Filter {
    project: Some("acme".to_string()),
    without_tag: Some("unbilled".to_string()),
    ..Filter::default()
};
```

hourline 0.4.0, Rust 1.100.

---

**gquayle** commented on 2026-11-24

+1 from weekboard. Please keep in mind that weekboard builds and takes apart `Filter` values of its own, so I'd rather not have to change it to upgrade.

While you're in there: `Timesheet::dates` cost me an afternoon. On a `DateRange`, `dates()` gives you every date in it, so I wrote `for date in sheet.dates()` and got one go round the loop, with the whole range in `date`, because `Timesheet::dates` gives an `Option<DateRange>` and an `Option` is something you can loop over. It compiles, and it's wrong. Could it have a name that says what it gives?

---

**nashdown** commented on 2026-11-24

Yes to both, in 0.4.1. That makes it a minor release, so whatever we do has to leave every caller building as it is: billsmith and weekboard are in `callers/` for exactly that reason, and anyone else's code counts too. CONTRIBUTING.md's rule 6 has the rest.

I've put the signature I'd like on the branch, so we can agree on the shape:

```rust
impl Timesheet {
    pub fn without_tag(&self, name: &str) -> Timesheet
}
```

It panics with `todo!` for now; the body is yours. How it works inside is up to you.

Two follow-ups for the same release, once that's in:

1. Every option we add to `Filter` will have this same conversation. I'd like a way of choosing entries that we can add the next condition to without anyone having to change their code.
2. `dates` needs a better name, and the old one has to keep working until 0.5.0.

---

**tbirchwood** commented on 2026-11-25

Before we tag 0.4.1, four other changes have been suggested for `hourline-core`. I'd like to know which of them could go in a minor release and which have to wait for 0.5.0, and why, before anyone writes them:

1. **`Select` gets a second method that every rule must write**, for report headings:

   ```diff
    pub trait Select {
        fn selects(&self, entry: &Entry) -> bool;
   +    fn describe(&self) -> String;
    }
   ```

   `Filter` and anything else in hourline that implements `Select` would get a `describe` in the same change.

2. **`Logged` gets a third variant**, for an entry written `09:00-` whose end isn't known yet:

   ```diff
    pub enum Logged {
        Span { start: TimeOfDay, end: TimeOfDay },
        Amount(Duration),
   +    Running { start: TimeOfDay },
    }
   ```

   hourline's own `match`es on `Logged` would get the new arm in the same change.

3. **`Timesheet::from_entries` takes anything that gives entries**, not only a `Vec`:

   ```diff
   -pub fn from_entries(entries: Vec<Entry>) -> Timesheet
   +pub fn from_entries(entries: impl IntoIterator<Item = Entry>) -> Timesheet
   ```

   A `Vec<Entry>` is one of those, so everything that passes one today goes on passing one.

4. **A new feature, `iso-weeks`, on by default**, that adds one new function and changes nothing else:

   ```diff
    [features]
   +default = ["iso-weeks"]
   +iso-weeks = []
   ```

   ```rust
   #[cfg(feature = "iso-weeks")]
   pub fn iso_week(date: Date) -> (i32, u8)
   ```

   `hourline-core` has no features today, so nothing that's there now moves behind it.
