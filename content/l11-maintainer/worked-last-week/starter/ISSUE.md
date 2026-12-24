# `--project acme` total is too high since upgrading to main (#131)

**Opened by ojuniper** on 17 November 2026 · labels: `bug`, `regression`, `help wanted`

**hourline version:** built from `main` on 12 November (`hourline version` still says 0.4.0). Before that, the 0.4.0 release.
**Rust:** stable, macOS

## What happens

I invoice each client every Friday from that week's timesheet, and on 0.4.0 the totals were always right. On Thursday 12 November I installed hourline from `main` to get the fix for weeks starting on Sunday (#121), and on the Friday the total for one client was higher than it should be. Here is that week cut down to four entries:

```
2026-11-09 Mon
09:00-12:30  acme/website     Checkout fixes
13:30-15:00  acme-labs/kiosk  Menu screen      #design
2026-11-10 Tue
2h           acme/app         Release
1h           internal         Planning
```

```
$ hourline total --project acme week.hours
7h 00m
```

## What I expected

`5h 30m`: three and a half hours on `acme/website` and two on `acme/app`. That's what 0.4.0 says for the same file.

## What I've tried

- `hourline report week.hours` lists all four projects with the right times, and the right total of 8h 00m.
- `hourline total --project acme/website week.hours` gives 3h 30m, which is right.
- I went back to 0.4.0 to send the invoice, so I'm fine for now, but I'd like the Sunday fix.

---

**tbirchwood** commented on 18 November:

Confirmed. With the timesheet above, `v0.4.0` gives 5h 30m and `main` gives 7h 00m. I don't know which change did it, and there's a lot on `main` since 0.4.0, so I'd rather not guess. Whoever picks this up: please find the commit, so the fix goes where the mistake is.

---

**gquayle** commented on 17 December:

This may be unrelated, but it's `main` getting worse since 0.4.0, so I'll put it here. `hourline check two-years.hours` (2.1 MB, about 52,000 lines) takes 40 seconds on `main`, and on 0.4.0 it finishes before I've let go of the key. The output is the same. `strace -c` says `main` makes a little over two million `read` calls for that file, and 0.4.0 makes a handful.

---

**nashdown** commented on 18 December:

Thanks, both. Leaving this as one issue for now. The totals are the bug to fix. For the slow reading, finding the commit that did it would be enough for the moment.
