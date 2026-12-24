# Pull request #190: report: Draw a rule above the total (#186)

Exported from the tracker on 2026-12-18.

- **Branch:** `total-rule` into `main`, opened by **rpellow** on 2026-12-15
- **Linked issue:** #186
- **Files changed:** `.cargo/config.toml`, `CHANGELOG.md`, `Cargo.toml`, `README.md`, `crates/hourline-report/Cargo.toml`, `crates/hourline-report/src/render/text.rs`, `tests/cli.rs`, and 30 files under `vendor/`
- **Checks:** all passing (lint, test on Linux, macOS and Windows, features, msrv)
- **Reviewers:** you (requested by nashdown)

## The issue: #186 Make the total stand out in the text report

> Opened by **mhollis** on 2026-11-30. Labels: `enhancement`, `help wanted`.
>
> In a long report the total gets lost: it's one more line after a blank one, and I've pasted the wrong number into an invoice more than once. Could the text report draw a line above the total, the way you would on paper?
>
> **tbirchwood** on 2026-12-01: Fair. A rule as wide as the table, in place of the blank line, text format only. Open to anyone.

## Description

> **rpellow:** Closes #186.
>
> The text report now draws a rule above the total:
>
> ```
> acme/app      15h 45m
> acme/website   9h 30m
> bramble/api   16h 45m
> internal       4h 45m
> ─────────────────────
> Total         46h 45m
> ```
>
> I've moved `render/text.rs` onto tabwright, which I use at work for exactly this. It lines columns up by display width, so it will cope if names ever allow wide characters, and it has frames, wrapping and colour, which we'll probably want for the text report sooner or later. The table code in `text.rs` is shorter than it was.
>
> Following CONTRIBUTING.md, tabwright and what it needs are copied into `vendor/` as path dependencies, and `[workspace] exclude` keeps them out of the workspace. One of them, fillchar, comes from its author's own registry, so I've added `.cargo/config.toml` to take it from `vendor/wharf` instead; nothing goes to the network.
>
> **How it was tested:** `cargo test --workspace` and the rest of CI; the unit test in `text.rs` and the sample report in `tests/cli.rs` have the rule in them now.

## Conversation

> **nashdown** on 2026-12-16: Thanks, Rowan. The rule is what tbirchwood asked for and the output looks right. I'll be honest: I didn't expect a dependency for this, and rule 5 says we agree one on an issue first.
>
> Could you take the review? Before we say yes or no to tabwright I'd like to know what we'd really be taking on. How much does it bring with it, and is anything there twice? Has someone read what runs at build time? Do the licences and the sources meet rule 5? glyphspan I know, half the terminal crates around use it; the rest are new to me.
>
> And whatever we decide, I'd like rule 5 written down where CI can check it, as a `deny.toml` for cargo-deny, so the next pull request like this is caught by a machine instead of by luck.
>
> **rpellow** on 2026-12-16: Fair enough. Happy to change it either way.
