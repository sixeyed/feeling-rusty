<!-- stage: core -->
Go through the functions one at a time and ask of each parameter: does this function need to keep the value, change it, or just look at it? Nearly everything here just looks.

---

A parameter of type `Vec<String>` or `String` takes ownership, so passing a variable in moves it and the caller can't use it again. A `&` parameter borrows for reading, a `&mut` parameter borrows for changing. For text you only read, the parameter type is `&str`; when you need to store it in a collection, make an owned copy at that point with `.to_string()`.

---

Start by pasting the five signatures from the brief over the existing ones, then recompile and follow the errors. Two will be left: `add_title` and `lend` each push a `&str` where the `Vec` holds `String`s, so convert at the push with `title.to_string()` and `member.to_string()`. The calls inside `lend` and `summary` need no `&`, because `shelf` is already a reference there.

<!-- stage: stretch1 -->
In each error message, find three places: where the first borrow starts, where the conflicting borrow happens, and where the first borrow is used *later*. That last one is the line to think about.

---

A borrow lasts from where the reference is created until the last place it is used, not until the end of the block. So you can often fix a clash by finishing with one reference before the conflicting use begins. Where you truly need to change a `Vec` while walking through it, a `for` loop won't do, because it holds a borrow for the whole loop. Loop over index numbers instead.

---

`welcome`: build the notice with `format!` before the `push`, keep it in a variable, and return that. `transfer`: read `loans.len()` before taking `&mut loans[index]`. `return_all`: use `let mut i = 0; while i < loans.len() { ... }`. When `loans[i].1 == member`, `loans.remove(i)` hands you the whole pair by value, so you can push its title onto the shelf, and you should not advance `i`, because the next loan has just slid into position `i`. Otherwise, add one to `i`.

<!-- stage: stretch2 -->
For each function, ask where the text you want to return actually lives. Was it made inside this function, or was it already inside something the caller passed in?

---

A local `String` is dropped when the function ends, so a reference to it can never be returned (error E0515). Either return the `String` itself, moving ownership out to the caller, or return a `&str` that points into one of the inputs. A `&String` from the shelf can be used wherever a `&str` is wanted, and `trim()` and slicing like `&text[..12]` give you `&str`s that point into the original text.

---

`due_notice`: change `-> &str` to `-> String` and make the `format!` the last expression. `longest_title`: start with `let mut longest = "";` (a `&str`, not a `String`) and assign `longest = title;` in the loop without cloning. `spine_label`: delete the `.to_string()` after `trim()`, so `trimmed` is a slice of `title`, and return `trimmed` or `&trimmed[..12]`.

<!-- stage: stretch3 -->
Look at which values the compiler lets you use twice without complaint and which it doesn't. `days_out` is passed to a function and then used again in the same body, and nobody minds. Why is `title` different?

---

Types like `u32`, `bool` and `char` are `Copy`: using one hands over a duplicate and the original stays valid, so calling `.clone()` on them is noise (clippy's `clone_on_copy`). `String` is not `Copy`, so it moves. Taking a `Copy` field out of a borrowed tuple, as in `loan.1`, is fine. Taking the `String` field out, or the whole tuple, is a move out of something you've only borrowed (E0507).

---

Change `catalogue_name` and `fine_notice` to take `title: &str`; the bodies then work as they are. In `fine_for`, drop both `.clone()` calls and use `days_out` directly. In `total_fines`, replace the destructuring line with `total += fine_for(loan.1);`. In `most_overdue`, make `title` a `&str` starting at `""`, assign `title = &loan.0;` and return `title`.
