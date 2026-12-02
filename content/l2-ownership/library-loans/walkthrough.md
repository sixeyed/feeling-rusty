<!-- stage: core -->
The first build reports half a dozen errors, and nearly all of them come from one mistake repeated: parameters typed `Vec<String>` and `String`. A parameter with an owning type takes the value away from the caller. `summary` shows the damage inside the file itself: `count_titles(shelf)` moves the shelf into `count_titles`, where it is dropped when that function returns, so the next line's `shelf.join(", ")` is a "borrow of moved value".

The fix is to decide, for each parameter, what the function needs:

- only reading: `&[String]` for the collections, `&str` for the text
- changing: `&mut Vec<String>`
- keeping: nothing here needs to keep its arguments whole

Once the signatures say that, most bodies compile untouched. `for t in shelf` over a slice gives `&String` items, and comparing one with a `&str` just works. In `lend`, `is_available(shelf, title)` needs no `&`: `shelf` is already a `&mut Vec<String>` and Rust lends it out as a shared slice for the length of that call.

The two places that need a real change are the pushes. A `Vec<String>` owns its strings, so it can't store a borrowed `&str`. This is the one moment where an allocation is correct: the shelf must own the title, so you make an owned `String` with `to_string()` at exactly the point where it is stored.

```rust
pub fn count_titles(shelf: &[String]) -> usize {
    shelf.len()
}

pub fn is_available(shelf: &[String], title: &str) -> bool {
    for t in shelf {
        if t == title {
            return true;
        }
    }
    false
}

pub fn add_title(shelf: &mut Vec<String>, title: &str) {
    shelf.push(title.to_string());
}

pub fn lend(
    shelf: &mut Vec<String>,
    loans: &mut Vec<(String, String)>,
    title: &str,
    member: &str,
) -> bool {
    if !is_available(shelf, title) {
        return false;
    }
    let mut position = 0;
    while shelf[position] != title {
        position += 1;
    }
    let book = shelf.remove(position);
    loans.push((book, member.to_string()));
    true
}

pub fn summary(shelf: &[String], loans: &[(String, String)]) -> String {
    let count = count_titles(shelf);
    let titles = shelf.join(", ");
    let on_loan = loans.len();
    format!("On the shelf ({count}): {titles}. Out on loan: {on_loan}.")
}
```

Notice that `lend` doesn't copy the title: `shelf.remove(position)` returns the `String` itself, and that same `String` moves into the loan. Moves are not the enemy. They are how a value changes hands for free.

The tempting wrong turn is to keep the owning parameters and write `count_titles(shelf.clone())`. It compiles, but it copies every title on the shelf just to count them, and `add_title` on a clone would add the book to a shelf nobody ever sees. Why `&[String]` and not `&Vec<String>`? A slice accepts a `Vec`, an array or part of either, and a read-only function has no use for anything a `Vec` adds. Clippy will tell you the same thing.

<!-- stage: stretch1 -->
All three functions break the same rule: while any `&` reference into a value is alive, nothing may change that value, and while a `&mut` is alive, nothing else may touch it at all. The key to fixing them is knowing when a reference stops being alive: at its last use, not at the end of the block.

In `welcome`, `first` points at the first `String` inside the `Vec`. `push` might have to move the whole `Vec` to a bigger allocation, which would leave `first` pointing at freed memory, and `first` is used again afterwards in the `format!`. Build the notice first, and `first` is finished with before the push.

`transfer` is the mirror image: `loan` is a `&mut` into `loans`, and `loans.len()` wants a shared borrow while `loan` is still to be used. Read the length before taking the mutable reference.

```rust
pub fn welcome(shelf: &mut Vec<String>, title: &str) -> String {
    let first = &shelf[0];
    let others = shelf.len() - 1;
    let notice = format!("{title} joins {first} and {others} others");
    shelf.push(title.to_string());
    notice
}

pub fn transfer(loans: &mut [(String, String)], index: usize, new_member: &str) -> String {
    let total = loans.len();
    let loan = &mut loans[index];
    loan.1 = new_member.to_string();
    format!(
        "loan {} of {total}: {} is now with {}",
        index + 1,
        loan.0,
        loan.1
    )
}

pub fn return_all(
    shelf: &mut Vec<String>,
    loans: &mut Vec<(String, String)>,
    member: &str,
) -> usize {
    let mut returned = 0;
    let mut i = 0;
    while i < loans.len() {
        if loans[i].1 == member {
            let (title, _member) = loans.remove(i);
            shelf.push(title);
            returned += 1;
        } else {
            i += 1;
        }
    }
    returned
}
```

`return_all` can't be fixed by reordering. `for loan in loans.iter()` borrows `loans` for the whole loop, and the body wants to remove from it. It also tries `shelf.push(loan.0)`, moving a `String` out of a loan it only has a reference to.

Here the borrow checker caught a real bug, not a technicality. Removing element `i` slides every later loan down one place, so the original loop would have skipped the loan after each one it removed, and its counter `i` would have drifted away from the real positions. With an index loop, each `loans[i]` is a short borrow that ends before `remove`, and `remove` returns the pair by value, so the title moves to the shelf with no copy. The `else` matters: only step forward when nothing was removed.

Cloning `first` in `welcome` would compile, but it allocates a `String` only to read it once. And looping over `loans.clone()` in `return_all` would keep the index bug while hiding it from the compiler.

<!-- stage: stretch2 -->
Error E0515, "cannot return reference to local variable", is Rust refusing to create a dangling reference. A `String` made inside a function is owned by that function and freed when it returns. A reference to it would point at memory that no longer holds the text.

So the question for each function is: who owns the text I want to return?

`due_notice` makes a brand new sentence. Nobody else owns it, so the caller must: return the `String` itself. Returning a value moves it out of the function, so nothing is freed and nothing is copied.

`longest_title` and `spine_label` are different. The answer is already in memory, inside the shelf or inside the title that was passed in. The broken versions copied it into a local `String` and then couldn't get the copy out. Don't copy, and the problem goes away: a reference that points into the input is valid for as long as the input is, and the caller owns that.

```rust
pub fn due_notice(title: &str, days: u32) -> String {
    format!("{title} is due back in {days} days")
}

pub fn longest_title(shelf: &[String]) -> &str {
    let mut longest = "";
    for title in shelf {
        if title.len() > longest.len() {
            longest = title;
        }
    }
    longest
}

pub fn spine_label(title: &str) -> &str {
    let trimmed = title.trim();
    if trimmed.len() > 12 {
        &trimmed[..12]
    } else {
        trimmed
    }
}
```

In `longest_title`, `longest` is a `&str` variable that points at different places over time: first at an empty string literal, then at whichever title is longest so far. Reassigning it copies a pointer and a length, never the text. `longest = title` works even though `title` is a `&String`, because Rust converts `&String` to `&str` automatically.

In `spine_label`, `trim()` returns a slice of the string it was called on, and `&trimmed[..12]` is a slice of that slice. Both still point into the caller's `title`.

How does the compiler know these returned references are tied to the input? Each function has exactly one reference parameter, so the returned reference is assumed to borrow from it. When there are several reference parameters you have to say which one, and that is level 5's subject.

The mistake to avoid is making all three return `String`. It compiles, but every call allocates a copy of text the caller already has. The address tests are there to catch that.

<!-- stage: stretch3 -->
`fine_notice` has the most instructive error. It passes `days_out` to `fine_for` and then uses it again in the `format!`, and passes `title` to `catalogue_name` and uses it again. Only `title` is an error. The difference is the `Copy` trait: a `u32` is a few bytes with nothing to clean up, so Rust duplicates it on every use and the original stays valid. A `String` owns heap memory, so duplicating it silently would be expensive, and Rust moves it instead.

That doesn't mean "clone the `String`". `catalogue_name` only reads the title, so it should borrow it, and then `fine_notice` can borrow too.

```rust
pub fn fine_for(days_out: u32) -> u32 {
    if days_out <= FREE_DAYS {
        return 0;
    }
    let fine = (days_out - FREE_DAYS) * PENCE_PER_DAY;
    fine.min(MAX_FINE)
}

pub fn catalogue_name(title: &str) -> String {
    title.trim().to_uppercase()
}

pub fn fine_notice(title: &str, days_out: u32) -> String {
    let fine = fine_for(days_out);
    let name = catalogue_name(title);
    format!("{name}: {days_out} days out, fine {fine}p. Please return {title}.")
}

pub fn total_fines(loans: &[(String, u32)]) -> u32 {
    let mut total = 0;
    for loan in loans {
        total += fine_for(loan.1);
    }
    total
}

pub fn most_overdue(loans: &[(String, u32)]) -> &str {
    let mut title = "";
    let mut most_days = 0;
    for loan in loans {
        if loan.1 > most_days {
            most_days = loan.1;
            title = &loan.0;
        }
    }
    title
}
```

In `total_fines`, `loan` is a `&(String, u32)`. A tuple is only `Copy` if everything in it is, and this one contains a `String`, so `let (_title, days) = *loan;` tries to move the tuple out from behind a reference. But you can reach in for the `Copy` field on its own: `loan.1` copies the number and leaves the tuple alone. (Writing the pattern as `(_, days)` would also compile, because `_` binds nothing and so moves nothing. `loan.1` says it more plainly.)

`most_overdue` is stretch 2 again in different clothes: `title = loan.0` is a move out of a borrowed tuple, and cloning to get round it runs straight into E0515 when you return `&title`. Borrow instead: `&loan.0`.

That leaves the `.clone()` calls on `u32`s in `fine_for`. They compile and they do no harm, which is why it takes clippy to point them out: cloning a `Copy` value is exactly the same as using it. A good habit to take from this: when you see `.clone()`, ask what is being duplicated. For a `Copy` type the call is noise. For a `String` it is an allocation, and you should know why you need a second owner.
