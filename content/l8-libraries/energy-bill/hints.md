<!-- stage: core -->
Two jobs, in this order. First make the tests able to see the bug: every place in `bill`, or in a function it calls, that asks the computer for the time should ask `clock` instead. Then look at what `days_since` counts, and compare it with what the doc comment on `bill` asks for.

---

`clock.now()` is the `Clock` trait's one method. The bug is the difference between whole 24-hour periods between two moments and midnights crossed between them: 09:00 on 1 March to 00:00 on 31 March is 29 periods and fifteen hours, but 30 midnights. `duration_since(UNIX_EPOCH)` and `as_secs()` take any `SystemTime` to seconds.

---

In `bill`, read the clock once, at the start, and use that one time for the bill, for the account and in `days_since`, which needs it as a parameter. The fix is in `days_since`, which divides the gap between the two times by a day's length: think about what to divide instead, so that the answer counts midnights.

<!-- stage: stretch1 -->
Three pieces: the trait and `EmailNotifier` in the library, the fake in `tests/fakes/mod.rs`, and the new `send_bill`. Write the fake before you change how `send_bill` sends, then read what it recorded in the failing tests.

---

`Notifier::send` takes `&self`, yet the fake has to change every time it's called: that's the job `RefCell` did in Band practice. For the retries, a loop can end early with `break`, and `Iterator::any` stops at the first `true`.

---

In `send_bill`, the starter's inner loop is where the customers' complaint comes from: look at what it does after a try succeeds. That loop needs a way out, and the number `send_bill` returns counts notifiers, not successful tries.

<!-- stage: stretch2 -->
Write the two properties before you change any code, and run them on the starter. Each prints a minimal failing input: work that input through the function by hand. Both bugs are in how the money is held on its way through.

---

A property with two inputs has two `name in strategy` arguments, separated by a comma. `instalments` rounds a share held as an `f64`, and `parse_pounds` multiplies an `f64` by 100 and truncates with `as`. Both fixes keep the money in integers the whole way through: `u64` has `%` as well as `/`.

---

The fixes are in `instalments` and `parse_pounds`, and they share nothing. In `parse_pounds`, don't turn the whole amount into one number: the text holds two whole numbers either side of the point, and the brief's rules are about the text, so they're checked, each one able to end the function with `None`, before either number is read.

<!-- stage: stretch3 -->
Change the code first and the snapshot second. The stage is about reading the difference the test prints before you accept it, so let the snapshot test fail once.

---

`{:<30}` pads text on the right to 30 characters and `{:>10}` pads on the left to 10. Make the amount into text with `format_pounds` before you pad it, so it moves as one piece. `"-".repeat(10)` makes the rule, and a width works on it as on any other text.

---

Three lines share one layout, so a small private function that takes a label and an amount in pence and gives back one finished line saves writing the widths three times; `invoice` puts the heading, the blank line and those lines together. When the snapshot test fails, check that only the lines you meant to change are marked, then put the output it prints in full into `tests/snapshots/invoice.txt`.
