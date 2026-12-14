<!-- stage: core -->
Take the rule's four bullet points one at a time, and turn each into a test before you write any code. What does a customer do to a card, and what can you look at afterwards to see whether the rule held?

---

A test buys drinks with `card.buy()`, which hands back a `Price` you can compare with `assert_eq!`, and reads `card.stamps()` afterwards. A `for _ in 0..9` loop buys nine drinks. For the code, the decision in `buy` turns on the card's `stamps` field, compared with `STAMPS_TO_FILL`.

---

In `tests/stamps.rs`, give each of the brief's bullets a test of its own; the one about the 10th drink proves the most, so have it check the drinks before the 10th as well as the 10th itself. In `buy`, the price depends on the card as it is before this drink, and the brief's bullets say what happens to the stamps for each price.

<!-- stage: stretch1 -->
Three tests, one for each attribute, and each has an obvious subject: one of the new things panics, one returns a `Result`, and one is a rule nobody has decided on yet. For the code, which one is a bug in the caller and which is bad input from outside?

---

`assert!(condition, "message with {stamps}")` is the panic in `with_stamps`. `str::strip_suffix` takes the `/9` off the end and gives back an `Option`; `str::parse::<u32>` reads the number, and refuses a minus sign. `ok_or` turns an `Option` into a `Result`, ready for `?`. `Display` for `Card` is one `write!`.

---

In `tests/card_text.rs`, the `should_panic` test calls `with_stamps` with too many stamps, and the two `Result` tests use `?` on a `parse`. In `from_str`, deal with the shape of the text first, so anything that isn't a number followed by `/9` has become `NotACard` before you look at how big the number is; only a number that read cleanly can be `TooManyStamps`.

<!-- stage: stretch2 -->
There are three pieces: the two helpers, `save` and `load`, and the tests that use them. What has to be true of a temporary directory's name for two tests running at the same time, and when should the directory go?

---

`std::env::temp_dir().join(name)` is a path inside the system's temporary directory. A `static` `AtomicU32` and its `fetch_add` count without a lock, as in Level 6, and `std::process::id()` tells one test program from another. `Drop::drop` can't return an error, and `let _ =` throws one away. In `load`, `map_err` swaps a `ParseCardError` for an `io::Error`.

---

`TempDir::new` is where the brief's rule about names lives: the brief names two kinds of "at the same time", and each part of the name should rule out one of them. `drop` undoes what `new` made, from what the struct kept. `card_with` can reach its stamps either way the card's API allows. In `load`, the brief's two rules about the text both apply between reading the file and handing back a `Card`.

<!-- stage: stretch3 -->
Every tenth drink from an empty card is free. If you counted every drink this card has ever had since it was last empty, the round included, what would a free drink be?

---

Integer division `/` and remainder `%` do it: in a count of drinks since the card was last empty, `/ 10` is how many free drinks there were and `% 10` is the stamps left over. `stamps + drinks` is that count, until `drinks` gets near `u32::MAX`.

---

All the arithmetic lives in `free_drinks_in`, and `buy_round` only uses its answer. The hard part is the sum from hint 2: arrange the work so that `drinks`, the number that can be huge, is never what you add to. The unit tests go in a `#[cfg(test)] mod tests` at the bottom of `src/lib.rs`; a full card, a round that exactly fills one, an empty round and `u32::MAX` drinks are the edge cases worth a test each.
