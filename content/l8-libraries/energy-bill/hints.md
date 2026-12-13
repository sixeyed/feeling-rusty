<!-- stage: core -->
Two jobs, in this order. First make the tests able to see the bug: every place in `bill`, or in a function it calls, that asks the computer for the time should ask `clock` instead. Then look at what `days_since` counts, and compare it with what the doc comment on `bill` asks for.

---

`clock.now()` is the `Clock` trait's one method. The bug is the difference between whole 24-hour periods between two moments and midnights crossed between them: 09:00 on 1 March to 00:00 on 31 March is 29 periods and fifteen hours, but 30 midnights. `duration_since(UNIX_EPOCH)` and `as_secs()` take any `SystemTime` to seconds.

---

In `bill`, read the clock once, at the start, and use that one time for the bill, for the account and in `days_since`, which needs it as a parameter. The fix is in `days_since`, which divides the gap between the two times by a day's length: think about what to divide instead, so that the answer counts midnights.

<!-- stage: stretch1 -->
Three pieces: the trait and `EmailNotifier` in the library, the fake in `tests/fakes/mod.rs`, and the new `send_bill`. Write the fake before you change how `send_bill` sends, then read what it recorded in the failing tests.

---

The fake keeps its notices in a `RefCell<Vec<String>>`, changed through `borrow_mut` in `send` and read through `borrow` in `sent`, which hands back a copy. `#[derive(Default)]` makes an empty one for `new`. To leave a loop early there's `break`, and `Iterator::any` stops at the first `true`.

---

`send_bill`'s starter loop is the customers' complaint: it keeps sending after a notice has got through. In the new `send_bill`, each notifier gets tries of its own that end at its first success, and the count goes up once for each notifier that got through, however many tries it took.

<!-- stage: stretch2 -->
Write the two properties before you change any code, and run them on the starter. Each prints a minimal failing input: work that input through the function by hand. Both bugs are in how the money is held on its way through.

---

A property with two inputs has two `name in strategy` arguments, separated by a comma. `instalments` rounds a share held as an `f64`, and `parse_pounds` multiplies an `f64` by 100 and truncates with `as`. Integer `/` and `%` share pence out exactly, and `strip_prefix`, `split_once` and `parse::<u64>()` take text apart.

---

In `instalments`, integer division gives what every month can pay, what it leaves over is a number of pennies, and the brief says which months take them. In `parse_pounds`, the pounds and the pence are two whole numbers either side of the point: check the brief's rules on the text of each before reading either as a number.

<!-- stage: stretch3 -->
Change the code first and the snapshot second. The stage is about reading the difference the test prints before you accept it, so let the snapshot test fail once.

---

`{:<30}` pads text on the right to 30 characters and `{:>10}` pads on the left to 10. Make the amount into text with `format_pounds` before you pad it, so it moves as one piece. `"-".repeat(10)` makes the rule, and a width works on it as on any other text.

---

Three lines share one layout, so a small private function that takes a label and an amount in pence and gives back one finished line saves writing the widths three times; `invoice` puts the heading, the blank line and those lines together. When the snapshot test fails, check that only the lines you meant to change are marked, then put the output it prints in full into `tests/snapshots/invoice.txt`.
