<!-- stage: core -->
One declaration, one conversion, and one call that keeps its `CString` alive:

```rust
use std::ffi::{CString, c_char};

unsafe extern "C" {
    /// C's `size_t strlen(const char *s)`: the bytes before the first NUL.
    fn strlen(text: *const c_char) -> usize;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhraseError {
    InteriorNul { at: usize },
}

pub fn to_c(text: &str) -> Result<CString, PhraseError> {
    CString::new(text).map_err(|error| PhraseError::InteriorNul {
        at: error.nul_position(),
    })
}

pub fn c_len(text: &str) -> Result<usize, PhraseError> {
    let text = to_c(text)?;
    // SAFETY: `text` is a CString, so the pointer is to a NUL-terminated
    // string, and `text` lives until the end of the function, after the call.
    Ok(unsafe { strlen(text.as_ptr()) })
}
```

`CString::new` is where Rust's strings and C's disagree. A `&str` may hold a zero byte anywhere, and C would read it as the end of the string, so the conversion refuses rather than hand C a shorter phrase than you meant. The error owns the bytes it was given, and `nul_position` says where the trouble starts. `CString::new` also copies: the `CString` is a new allocation with the NUL on the end.

`as_ptr` is a borrow the compiler can't follow. The pointer is valid for as long as the `CString` is, in the docs' words, but a raw pointer has no lifetime, so nothing stops you using it after the `CString` is gone. A temporary lives until the end of the statement it's made in, so `strlen(to_c(text)?.as_ptr())` in one statement is fine, and `let p = to_c(text)?.as_ptr();` followed by the call is not: the `CString` is freed at that semicolon. That's the case `dangling_pointers_from_temporaries` warns about. It doesn't see every case, though, which is why Miri is there: it reported the second spelling as a read of freed memory, where one ordinary run of the tests passed four of six and failed two with wrong lengths.

The `unsafe extern "C"` block is a promise, the reason it's `unsafe`: that a function called `strlen` exists, takes a `*const c_char` and returns a `size_t`. Get the types wrong and nothing complains until it misbehaves. Since Rust 1.82 an item in the block can be marked `safe fn`, so that calling it needs no `unsafe` block, but `strlen` reads through a pointer, so it stays unsafe.

`strlen` counts bytes: "Danke schön" is eleven characters and twelve bytes, since ö takes two in UTF-8, and that's the number the firmware needs to size a buffer.

<!-- stage: stretch1 -->
Both functions borrow the bytes as a `&CStr`, and differ only in what they do with bytes that aren't UTF-8:

```rust
/// Reads a string from C, which must be UTF-8.
///
/// # Safety
///
/// `text` must be non-null and point to a NUL-terminated string that stays
/// unchanged, and in place, for the length of the call.
pub unsafe fn from_c(text: *const c_char) -> Result<String, PhraseError> {
    // SAFETY: the caller promises a valid, NUL-terminated string.
    let text = unsafe { CStr::from_ptr(text) };
    match text.to_str() {
        Ok(text) => Ok(text.to_string()),
        Err(error) => Err(PhraseError::NotUtf8 {
            valid_up_to: error.valid_up_to(),
        }),
    }
}

/// Reads a string from C, putting U+FFFD in place of any bytes that are not
/// UTF-8.
///
/// # Safety
///
/// As for `from_c`.
pub unsafe fn from_c_lossy(text: *const c_char) -> String {
    // SAFETY: the caller promises a valid, NUL-terminated string.
    let text = unsafe { CStr::from_ptr(text) };
    text.to_string_lossy().into_owned()
}
```

`CStr::from_ptr` walks the bytes to the NUL to find the length, which is why everything depends on the NUL being there: without it, the walk carries on into whatever memory comes next. Miri reports that as a read past the end of the allocation, since `FromC` allocates exactly the bytes it's given. The other promise is lifetime. The `&CStr` that `from_ptr` gives has a lifetime "inferred from its usage", the docs say, which is to say none the compiler checks, so these functions copy the text into a `String` before they return rather than hand back a borrow of C's memory that could outlive it.

`to_str` and `to_string_lossy` are the two honest answers to bytes that aren't UTF-8. A key from the firmware has to be exactly right, so `from_c` refuses and says where the bytes went wrong, here at the `0xE9` that Latin-1 uses for é. Text to show a person can survive a replacement character, so `from_c_lossy` keeps going. `to_string_lossy` gives a `Cow`: a borrow when no replacement was needed, a new `String` when one was, and `into_owned` copies only in the first case.

Neither function checks for null; its `# Safety` section makes that the caller's promise. A function C calls can't ask for promises, which is the next stage.

<!-- stage: stretch2 -->
Every check returns a code before anything is read through a pointer or written to `out`, and only then is there one `unsafe` write:

```rust
unsafe fn argument(text: *const c_char) -> Result<String, c_int> {
    if text.is_null() {
        return Err(PB_NULL_POINTER);
    }
    // SAFETY: not null, and the caller promises the rest.
    unsafe { from_c(text) }.map_err(|_| PB_NOT_UTF8)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn phrase_book_lookup(
    language: *const c_char,
    key: *const c_char,
    out: *mut c_char,
    out_len: usize,
) -> c_int {
    if out.is_null() {
        return PB_NULL_POINTER;
    }
    // SAFETY: the caller promises each is null or a valid C string.
    let (language, key) = match unsafe { (argument(language), argument(key)) } {
        (Ok(language), Ok(key)) => (language, key),
        (Err(code), _) | (_, Err(code)) => return code,
    };
    let book = PhraseBook::standard();
    let Some(text) = book.phrase(&language, &key) else {
        return PB_UNKNOWN_PHRASE;
    };
    if text.len() >= out_len {
        return PB_TOO_SMALL;
    }
    // SAFETY: `out` has room for `out_len` bytes, which is more than
    // `text.len()`, so the text and the NUL after it both fit. `text` is in
    // the phrase book this call built, which the caller can't point into, so
    // the two don't overlap.
    unsafe {
        ptr::copy_nonoverlapping(text.as_ptr().cast::<c_char>(), out, text.len());
        out.add(text.len()).write(0);
    }
    PB_OK
}
```

The `# Safety` section on the real thing says each pointer is null or valid, and `out` has `out_len` writable bytes. The null part it checks itself.

Since Rust 1.81 a panic that reaches the edge of an `extern "C" fn` aborts the process, as the Rustonomicon describes; before that, letting it unwind into C was a long-standing soundness hole. `extern "C-unwind"` is the ABI for code that means to unwind across the boundary, which a C caller can't handle. An abort is safe, but it's still the translator switching off, so the function's errors are all return codes and nothing in it can panic. The size check is where an innocent-looking version panics: slicing `&mut out[..text.len() + 1]` on a buffer made with `slice::from_raw_parts_mut` panics when it's too short. With `>=`, a buffer of exactly `len + 1` fits and one of `len` doesn't. `std::panic::catch_unwind` round the body, returning an error code for a panic, is a sensible backstop in a large function, but not a substitute for the checks.

`#[unsafe(no_mangle)]` is unsafe because an exported name can collide with another symbol of the same name in the program, and nothing checks it. The edition guide's reason is that symbol names are one global namespace across everything linked, and mangling is what normally keeps them apart. The tests' declaration in an `unsafe extern "C"` block is exactly what a C header does, so it only links if the name is exported, and nothing compares that declaration with the function it links to. The typed function pointer is what checks the signature: it only accepts a definition with the C ABI and those argument types. `copy_nonoverlapping` copies bytes as they are, so `c_char`'s sign never comes into it; the `cast` changes the pointer's type and nothing else.

<!-- stage: stretch3 -->
`into_raw` gives the string away, and the free function is the only way back:

```rust
fn hand_out(text: &str) -> *mut c_char {
    to_c(text).map_or(ptr::null_mut(), CString::into_raw)
}

/// ... The caller owns the string and frees it with `phrase_book_free_string`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phrase_book_translate(
    language: *const c_char,
    key: *const c_char,
) -> *mut c_char {
    // SAFETY: the caller promises each is null or a valid C string.
    let (Ok(language), Ok(key)) = (unsafe { argument(language) }, unsafe { argument(key) }) else {
        return ptr::null_mut();
    };
    PhraseBook::standard()
        .phrase(&language, &key)
        .map_or(ptr::null_mut(), hand_out)
}

// phrase_book_introduce is the same, with PhraseBook::introduce and `name`.

#[unsafe(no_mangle)]
pub unsafe extern "C" fn phrase_book_free_string(text: *mut c_char) {
    if text.is_null() {
        return;
    }
    // SAFETY: the caller promises `text` came from `CString::into_raw` in
    // `hand_out` and hasn't been freed, so it's ours to take back once.
    drop(unsafe { CString::from_raw(text) });
}
```

`CString::into_raw` is `mem::forget` with the pointer kept: the bytes stay allocated, and Rust has given up the job of freeing them. The docs are blunt about what comes next. The pointer "must be returned to Rust and reconstituted using `CString::from_raw` to be properly deallocated", and C's `free` must not be used on it, since Rust's allocator is Rust's business. Even where Rust's default allocator calls `malloc` underneath, as `System` does on macOS and Linux for ordinary alignments, a program with another `#[global_allocator]` would not, so the only promise a library can make is its own free function. The reverse holds too: a string from C's `malloc` is never given to `from_raw`.

`from_raw` finds the length again with `strlen`, so C mustn't move the NUL in between, and calling it twice on one pointer is a double free. That's why the function's `# Safety` section says "not yet freed", and why the free accepts null: C code is used to `free(NULL)` doing nothing.

`as_ptr` on a local `CString` is the classic mistake here. The pointer looks fine, and the string is freed as the function returns, so C gets a dangling pointer and the free later frees it again. The counting allocator sees that as a string with no bytes behind it. Miri sees it too, along with the leak from a free that does nothing and the wrong allocator from C's `free`, on the default heap of `tests/stretch3_ownership.rs`. The counting tests can't tell Rust's heap from C's, which is why Miri gets a file without them.
