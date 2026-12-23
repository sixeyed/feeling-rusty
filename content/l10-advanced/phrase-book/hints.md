<!-- stage: core -->
Two questions for each function: what can stop a Rust string becoming a C string, and how long does the C string have to stay alive for C to read it safely?

---

`CString::new` gives a `Result` whose error, `NulError`, knows where the NUL is, and `map_err` turns it into your own error. `CString::as_ptr` lends the bytes as a `*const c_char`. The declaration of `strlen` goes in an `unsafe extern "C"` block at the top of `src/ffi.rs`.

---

`c_len` builds on `to_c`, so `?` hands the error on for free. The work is in where the `CString` lives: it must outlive the call to `strlen`, which means giving it a name of its own, or using it inside the very statement that makes it, never taking the pointer in one statement and calling C in the next.

<!-- stage: stretch1 -->
The bytes C hands you are only borrowed, and may not be UTF-8. What does each function do when they aren't, and which of them can never fail?

---

`CStr::from_ptr` borrows the bytes; `CStr::to_str` and `Utf8Error::valid_up_to` give the strict answer, and `CStr::to_string_lossy` the forgiving one, as a `Cow` that `into_owned` turns into a `String`.

---

Both functions start the same way, with one `unsafe` block that turns the pointer into a `&CStr`, and its `// SAFETY:` comment points at the promise in the function's `# Safety` section. After that, nothing is unsafe: one matches on `to_str`, and the other hands back what `to_string_lossy` gives.

<!-- stage: stretch2 -->
List every way a call from C can go wrong, from the pointers to the buffer. Each one has to end in a return code, before anything is read or written that could panic or isn't there.

---

`pointer.is_null()` for the checks, `from_c` from the last stage for the language and key, `std::ptr::copy_nonoverlapping` for the copy, and `add` and `write` for the NUL. A `let ... else` with an early `return` keeps each check to a few lines.

---

In `phrase_book_lookup`, the order is: every check that returns early, then the one `unsafe` block that writes to `out`, once the length check has proved that the phrase and its NUL fit. The size test is the subtle one: count the NUL, and remember the tests try a buffer of exactly the right size and one a byte short.

<!-- stage: stretch3 -->
Whoever allocates a string has to free it. When Rust hands a string to C, what stops Rust freeing it as the function returns, and what turns it back into something Rust will free?

---

`CString::into_raw` hands the string over and `CString::from_raw` takes it back; dropping what `from_raw` gives frees it. A null check comes first in the free function, as in `free(NULL)`.

---

The two functions that hand strings out read their arguments as `phrase_book_lookup` does, and a small helper of your own can turn any text into a pointer C owns, or null if it can't. In `phrase_book_free_string`, the `// SAFETY:` comment is where you say why this pointer is yours to take back exactly once.
