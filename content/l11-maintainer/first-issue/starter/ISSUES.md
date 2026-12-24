# Open issues

The open issues on hourline's tracker, exported on 20 November 2026, newest first. Each shows its labels, who it is assigned to, its comments and any pull request linked to it.

---

## #121 Weekly report counts Sunday in the following week

**Opened by ffenwick on 16 Nov 2026** · Labels: `bug`, `help wanted` · Assignee: none

**hourline version:** 0.4.0, installed with `cargo install --path crates/hourline-cli`

I invoice weekly, Monday to Sunday, and the weekly report doesn't agree with my invoices. Time I put in on a Sunday turns up in the week after.

A cut-down timesheet that shows it, `october.hours`:

```
2026-10-30 Fri
09:00-12:30  acme/website   Checkout page
13:30-17:00  acme/website   Checkout page
2026-11-01 Sun
10:00-12:00  bramble/app    Release prep  #weekend
2026-11-02 Mon
09:00-11:00  acme/website   Review fixes
```

What I get:

```
$ hourline report --by week october.hours
Fri 30 Oct 2026 to Mon 2 Nov 2026

Week of Sun 25 Oct 2026   7h 00m
Week of Sun 1 Nov 2026    4h 00m

Total                    11h 00m
```

What I expected: the week of Monday 26 October with 9 hours (Friday's 7 and Sunday's 2), and the week of Monday 2 November with 2. The README says weeks run from Monday to Sunday. The headings all say "Sun" too, which can't be right either.

The total is fine, and `--by day` puts every entry on the right day.

> **nashdown** (maintainer) commented on 17 Nov 2026
>
> Thanks, reproduced on `main` with your file, and with others. The README is right: weeks run Monday to Sunday, as in ISO 8601, and each heading should name its Monday. Nobody is working on this, so it's open to anyone who'd like it. Please read CONTRIBUTING.md first, and say here if you're picking it up.

---

## #118 `check` should warn about entries longer than 12 hours

**Opened by pmarlowe on 9 Nov 2026** · Labels: `enhancement`, `good first issue` · Assignee: lstrand

I typed `09:00-23:00` instead of `09:00-13:00` last week and didn't notice until the invoice had gone out. `hourline check` already finds overlapping entries. Could it also warn about a single entry that's suspiciously long, say over 12 hours?

> **tbirchwood** (maintainer) commented on 10 Nov 2026
>
> Sounds useful, and small. A fixed limit of 12 hours is fine to start with. Marking it as a good first issue.

> **lstrand** commented on 12 Nov 2026
>
> I'd like to take this one, if nobody minds.

> **tbirchwood** (maintainer) commented on 12 Nov 2026
>
> It's yours, thanks! Assigned.

> **lstrand** commented on 18 Nov 2026
>
> Draft pull request is up as #124. It still needs a test for exactly 12 hours; I'll add that this week.

**Linked pull request:** #124 `cli: Warn about entries over 12 hours in check (#118)`, draft, by lstrand

---

## #113 Totals are short for a timesheet saved on Windows

**Opened by gquayle on 28 Oct 2026** · Labels: `bug`, `needs repro` · Assignee: none

Since I started editing my timesheet on my Windows laptop, `hourline total` comes out lower than it should. About an hour short last week. The file looks fine in the editor.

> **nashdown** (maintainer) commented on 29 Oct 2026
>
> Thanks for reporting it. I can't reproduce this. I made timesheets with Windows line endings, with a byte-order mark, and with both, and 0.4.0 totals all of them the same as the original. There are tests for both in `hourline-core` as well.
>
> Could you attach the file, or a cut-down copy that still comes out short? And tell us which editor saved it, the exact command you ran and what it printed. Until we can see it happen there's nothing to fix, so I've marked this `needs repro`.

> **tbirchwood** (maintainer) commented on 6 Nov 2026
>
> gquayle, any luck with a file that shows it? We'll keep this open for a while in case it turns up.

---

## #109 Round per day instead of per entry

**Opened by ovarga on 19 Oct 2026** · Labels: `enhancement`, `needs decision` · Assignee: none

`--round-up 15m` rounds every entry, so three 10-minute calls in one day come to 45 minutes. My client's contract rounds up to the quarter hour per day, which would be 30. Could there be a way to round per day?

> **tbirchwood** (maintainer) commented on 20 Oct 2026
>
> I can see the use. Before anyone writes code, though, we need to agree how it behaves. Per day, or per day and project? What happens with `--by tag`, where one entry can count in two groups? A new option, or a change to what `--round` means?

> **nashdown** (maintainer) commented on 22 Oct 2026
>
> I'm wary of a second rounding mode. Rounding per day means a group's total is no longer the sum of its entries, and the CSV output relies on that. I'd rather think about it together with invoicing (#97) than add it on its own.

> **ovarga** commented on 23 Oct 2026
>
> Happy to write the code once you've decided!

> **tbirchwood** (maintainer) commented on 24 Oct 2026
>
> Thanks, that would be great. This stays `needs decision` until we've talked it through, so please don't open a pull request for it yet.

---

## #104 Import time from calendar files (.ics)

**Opened by hcarrow on 6 Oct 2026** · Labels: `enhancement`, `help wanted`, `epic` · Assignee: none

Most of my time is already in my calendar. It would save a lot of typing if hourline could read an `.ics` export and turn each event into an entry.

> **nashdown** (maintainer) commented on 7 Oct 2026
>
> Yes please, in principle. It's a big piece of work, though: a reader for iCalendar files (and CONTRIBUTING.md says no dependencies, so we'd write our own), time zones, recurring events, a way to say which project an event belongs to, and somewhere for it all to live, probably a fourth crate. That's far too much for one pull request, and too much to review in one go.
>
> I'll split it into smaller issues that can be done one at a time, and link them here. Until they exist, please don't start on this one directly. If you'd like to help plan it, comment here.

> **hcarrow** commented on 30 Oct 2026
>
> Any news on the split? Happy to help with the time zone part.
