You're running the mail room of an office block. Every parcel is represented by its label, a `String` such as `"Asha: boots"`: who it's for, a colon, and what's inside. The shelf where parcels wait to be collected is a `Vec<String>`, oldest first. The logic in this challenge is small on purpose, because the real exercise is in the function signatures: each time a function is handed a parcel or a shelf, does it get to look at it, change it, or keep it?

<!-- stage: core -->
In Rust every value has exactly one owner. Passing a `String` or a `Vec` to a function hands it over (a *move*), and the caller can't use it afterwards. If the function shouldn't keep the value, it borrows it instead, through a reference. That gives three ways to take a parameter:

- `&T`, a shared borrow: the function may look, and the caller keeps the value.
- `&mut T`, a mutable borrow: the function may change the value, and the caller still keeps it.
- `T`, by value: the function owns it now. It can store it, change it, hand it back, or let it be thrown away.

Implement the three stubbed functions in `src/lib.rs`. Between them they use all three.

```rust
pub fn is_waiting(shelf: &[String], label: &str) -> bool
```

Whether a parcel with exactly this label is on the shelf. It only looks, so it borrows. `&[String]` is a slice of `String`s, and a caller with a `Vec<String>` passes `&shelf`.

```rust
pub fn check_in(shelf: &mut Vec<String>, parcel: String) -> usize
```

Puts the parcel at the end of the shelf and returns how many parcels are now waiting. The shelf is changed but still belongs to the caller, so it's `&mut`. The parcel is going to live on the shelf from now on, so the function takes it by value.

```rust
pub fn mark_fragile(parcel: String) -> String
```

Adds ` [FRAGILE]` (with the space in front) to the end of the label and gives the parcel back. A parcel that is already marked comes back unchanged. This one takes ownership and returns it, and it should change the `String` it was given, not build a second one.

```rust
let mut shelf = vec![String::from("Asha: boots")];

is_waiting(&shelf, "Asha: boots");        // true, and `shelf` is still yours

let parcel = String::from("Ben: glasses");
let parcel = mark_fragile(parcel);        // "Ben: glasses [FRAGILE]"
check_in(&mut shelf, parcel);             // 2; `parcel` has moved onto the shelf
```

<!-- stage: stretch1 -->
Three more functions, and this time **the parameter types are your decision**. For each parameter, ask what the function needs to do with it and what the caller will want to do with it afterwards. The names, the order of the parameters and the return types below are fixed. The tests in `tests/stretch1.rs` show exactly how each function is called, and they only compile if you choose the way they expect; if you get a `mismatched types` error pointing into the test file, it's the signature that needs to change, not the test.

`count_for(shelf, name) -> usize`

How many parcels on the shelf have a label that starts with `name`. The caller carries on using both the shelf and the name. The name might be a `String` the caller owns or a literal such as `"Asha"`.

`relabel(shelf, old, new) -> bool`

Finds the first parcel whose label is exactly `old` and replaces its label with `new`, in the same place on the shelf. Returns `true` if it found one, and `false` (with the shelf untouched) if not. The caller keeps the shelf and keeps `old`. The `new` label is a `String` the caller built for this purpose and has no further use for, and the function shouldn't need to copy it.

`dispatch(van) -> String`

The van, a `Vec<String>` of parcels, drives away. The function returns the manifest: `Dispatched`, a space, the number of parcels, then each label in square brackets with a space before it. Once a van has been dispatched it is gone for good, and code that tried to use it afterwards should not compile.

Results look like this:

```text
count_for   shelf of "Asha: boots", "Ben: kettle", "Asha: seeds" and the name "Asha"  ->  2
relabel     "Ben: kettle" to "Ben: kettle (room 4)"  ->  true, and the shelf shows the new label
dispatch    van of "Asha: boots", "Ben: kettle"  ->  "Dispatched 2 [Asha: boots] [Ben: kettle]"
dispatch    empty van  ->  "Dispatched 0"
```

<!-- stage: stretch2 -->
So far parcels have only moved *in*: onto a shelf, into a function. Now they have to move from one collection to another, and that is harder than it sounds, because a `Vec` won't let you take a `String` out by indexing. `let parcel = shelf[0];` would leave a hole in the shelf, so the compiler refuses it. You have to use a method that really removes the element and hands it to you.

The parameter types are your decision again, and `tests/stretch2.rs` shows the calls.

`unload(van, shelf) -> usize`

Moves every parcel from the van to the end of the shelf, keeping their order, and returns how many were moved. Afterwards the van is empty but still exists: the caller fills it up and unloads it again. No label should be copied.

`collect_for(shelf, name) -> Vec<String>`

Someone has come to the desk for their post. Takes every parcel whose label starts with `name` off the shelf and returns them, in shelf order, as a `Vec` the caller owns. The parcels left on the shelf keep their order. If nothing matches, the result is an empty `Vec` and the shelf is unchanged. The caller keeps the name.

```text
unload        van "Ben: kettle", "Cleo: maps" onto shelf "Asha: boots"
              ->  2; shelf is "Asha: boots", "Ben: kettle", "Cleo: maps"; van is empty

collect_for   shelf "Asha: boots", "Ben: kettle", "Asha: seeds" and the name "Asha"
              ->  "Asha: boots", "Asha: seeds"; shelf is "Ben: kettle"
```

Something to think about while you write `unload`: it changes two collections at once. What would have to be true of the caller's code for that to be allowed, and could a caller ever unload a shelf onto itself?

<!-- stage: stretch3 -->
A function can also hand back a borrow: a reference to something inside what it was lent, with no new `String` or `Vec` made at all. `&str` is a borrowed piece of text, and `&[String]` is a borrowed run of parcels.

The return types are given. The parameter types are yours, and this time the question isn't only "borrow or own" but *which* borrowed type accepts the most callers. The tests pass `String`s, string literals, whole `Vec`s, parts of a `Vec`, and an array.

`recipient(label) -> &str`

The name on the label: everything before the first colon. A label with no colon is all name, so the whole label comes back.

`oldest(shelf) -> &str`

The label of the parcel that has waited longest, which is the first on the shelf. An empty shelf gives `""`.

`overflow(shelf, capacity) -> &[String]`

The shelf has room for `capacity` parcels. Returns the ones that don't fit: everything after the first `capacity`. If they all fit, that's an empty slice.

```text
recipient   "Asha: boots"  ->  "Asha"
recipient   "Front desk"   ->  "Front desk"
oldest      shelf "Asha: boots", "Ben: kettle", "Cleo: maps"  ->  "Asha: boots"
overflow    the same shelf with capacity 2  ->  "Cleo: maps" (a slice with one parcel in it)
overflow    the same shelf with capacity 5  ->  an empty slice
```

Labels use plain ASCII, so slicing a label by position is safe.
