# Pull request #140: Add `hourline gaps`

Exported from the tracker on 2026-11-20.

- **Branch:** `gaps` into `main`, opened by you on 2026-11-18
- **Linked issue:** #78
- **Files changed:** `CHANGELOG.md`, `README.md`, `crates/hourline-cli/src/args.rs`, `crates/hourline-cli/src/commands.rs`, `crates/hourline-cli/src/lib.rs`, `crates/hourline-core/src/lib.rs`, `crates/hourline-core/src/sheet.rs`, `tests/gaps.rs`
- **Checks:** all passing (lint, test on Linux, macOS and Windows, features, msrv)
- **Description:** *No description provided.*

## The issue: #78 What did I forget to log?

> Opened by **pmarlowe** on 2026-07-14. Labels: `enhancement`, `help wanted`.
>
> I keep my time as clock spans, and at the end of most weeks my total is an hour or two short of what I actually worked. It's always the same thing: I came back from lunch or a call and didn't write the next entry down until later, and by then I'd lost track. Could hourline show me the holes in each day, the time between one entry and the next where nothing is logged? Then I could fill them in on Friday before the timesheet goes off.
>
> **nashdown** on 2026-07-16: Yes, I'd use this too. A command of its own seems right, `hourline gaps`, with a way to leave out the five-minute ones. Entries written as amounts have no place in the day, so they can't make or fill a gap. Open to anyone.

## Review

**tbirchwood** requested changes on 2026-11-20

> Thanks for taking this on: #78 has been waiting since the summer and I'd like it in 0.5.0. The idea is right and the output reads well. Eight comments below, and one more thing. The description is empty, so I had to work out from the diff what the command does and why. Please write one under the headings in CONTRIBUTING.md before I look again.

### Comment 1

`crates/hourline-cli/src/args.rs`, lines 165 to 171

```rust
            "--at-least" => {
                let text = value(&mut args, arg)?;
                parsed.at_least = text.parse().map_err(|kind| CliError::Parse {
                    path: arg.to_string(),
                    source: ParseError::new(0, kind),
                })?;
            }
```

> **tbirchwood:** `Parse` is for a mistake inside a timesheet. `hourline gaps --at-least soon notes.hours` prints `hourline: --at-least: line 0: ...` and exits 1, as if the file were broken. A bad value for an option goes the way `--round`'s does.

### Comment 2

`crates/hourline-cli/src/args.rs`, lines 172 to 174

```rust
            option if option.starts_with("--") => {
                return Err(usage(&format!("`{option}` is not an option for `gaps`")));
            }
```

> **tbirchwood:** Not a blocker, and tell me if you disagree: `gaps` takes a single option, so the message could just say which. Someone who typed `--by` because `report` has it then knows what to do instead of reaching for `hourline help`. Something like:
>
> ```suggestion
>             option if option.starts_with("--") => {
>                 return Err(usage(&format!(
>                     "`{option}` is not an option for `gaps`, which takes only `--at-least`"
>                 )));
>             }
> ```

### Comment 3

`crates/hourline-cli/src/commands.rs`, line 106

```rust
            gap.date.long().to_string(),
```

> **tbirchwood:** I think the `to_string()` is only here because `LongDate`'s `Display` ignores widths, so `{:<15}` on it does nothing. `Duration`, `Project` and `Tag` all go through `f.pad` for exactly this reason. Could `LongDate` do the same? Then this is plain `gap.date.long()`, without a `String` for every line, and the next person lining dates up in a table gets it for free.

### Comment 4

`crates/hourline-core/src/sheet.rs`, lines 59 to 63

```rust
    /// The entry the gap comes after. Of the entries before the gap, this is
    /// the one that ends last.
    pub before: Entry,
    /// The entry the gap comes before.
    pub after: Entry,
```

> **tbirchwood:** Every gap clones two whole entries, description and tags and all, and nothing ever changes them. `Overlap`, a few lines up, borrows its two from the timesheet instead. Could `Gap` do the same? Then it can be `Copy` as well, and nobody pays for a `String` they didn't ask for.

### Comment 5

`crates/hourline-core/src/sheet.rs`, line 203

```rust
    pub fn gaps(&self) -> Vec<Gap> {
```

> **tbirchwood:** Does this need to be a `Vec`? The command filters it and goes through it once, and I can see a report column or a pre-commit hook wanting only the first few. If it returns an iterator, a caller that wants a `Vec` can still `collect` one, and we're free to change how the gaps are found later without breaking anyone.

### Comment 6

`crates/hourline-core/src/sheet.rs`, line 212

```rust
        let mut latest = spans[0];
```

> **tbirchwood:** This panics when nothing in the timesheet is written as clock times, and plenty of people write nothing but amounts. An empty file does it too:
>
> ```
> $ printf '2026-11-02\n1h30m internal\n' | hourline gaps -
>
> thread 'main' (81604) panicked at crates/hourline-core/src/sheet.rs:212:31:
> index out of bounds: the len is 0 but the index is 0
> note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
> ```
>
> No clock times means no gaps, not a crash. This one has to be fixed before it goes in.

### Comment 7

`crates/hourline-core/src/sheet.rs`, lines 226 to 228

```rust
            if end > covered {
                latest = entry;
            }
```

> **tbirchwood:** Small one. `spans` is sorted by start time, so the entry you've just looked at is always the newest; the `if` isn't buying anything. I think this can be:
>
> ```suggestion
>             latest = entry;
> ```

### Comment 8

`tests/gaps.rs`, lines 21 to 29

```rust
#[test]
fn lists_the_gaps_between_entries() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-02 Mon\n\
         09:00-10:30  acme/website  Header layout\n\
         10:45-12:15  acme/website  Header layout\n\
         13:00-14:00  internal      Planning\n",
    );
```

> **tbirchwood:** Every timesheet in this file is a single day. Please add a test with two days in it. I ran the README's example on this branch and got Monday's lunch and nothing after it, so I suspect one day's entries are spilling into the next:
>
> ```
> $ hourline gaps --at-least 30m samples/november.hours
> Mon 2 Nov 2026   12:15-13:00     45m  between lines 6 and 7
> 1 gap, 45m in all
> ```
