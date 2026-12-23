Roamwell make a pocket translator: type a phrase, pick a language, and it shows you what to say. Its firmware is written in C, and its phrase book is this Rust crate, which the firmware will link as a library. Over four stages you'll hand phrases to C as C strings, read text back from C that may not be UTF-8, export Rust functions the firmware can call, and settle who frees each string that crosses the boundary. There's no translator on your desk, so the tests play the firmware's part: they call C's own library, and they call your functions the way C would.

**The crate.** `src/book.rs` has the phrase book, in plain safe Rust, brought out in `src/lib.rs` with `pub use`. You won't need to change it:

```rust
pub struct PhraseBook
impl PhraseBook {
    pub fn new() -> PhraseBook                                         // empty
    pub fn standard() -> PhraseBook                                    // the five phrases the translator ships with
    pub fn add(&mut self, language: &str, key: &str, text: &str)
    pub fn phrase(&self, language: &str, key: &str) -> Option<&str>
    pub fn introduce(&self, language: &str, name: &str) -> Option<String>  // "my-name", with {name} filled in
}
```

The standard book has the keys `hello`, `thank-you`, `station`, `bill` and `my-name` in English (`"en"`), French (`"fr"`), German (`"de"`) and Spanish (`"es"`): `PhraseBook::standard().phrase("fr", "station")` is `Some("Où est la gare ?")`. Everything you write goes in `src/ffi.rs`, which has only a doc comment so far, and the tests import it from `l10_phrase_book::ffi`.

**The 2024 edition.** This crate is `edition = "2024"`, as Leaky tap was, because that edition changed how the two FFI declarations you'll write are spelled, and the new spelling is the one to learn. A block of C declarations is `unsafe extern "C" { ... }`, where 2021 code you'll read writes `extern "C" { ... }`, and an exported name is `#[unsafe(no_mangle)]`, where 2021 writes `#[no_mangle]`. Both are `unsafe` because the compiler can't check what they claim. The 2024 edition also asks for an `unsafe` block round each unsafe operation inside an `unsafe fn`, so every one gets a `// SAFETY:` comment of its own. `src/lib.rs` denies `clippy::undocumented_unsafe_blocks` and `clippy::missing_safety_doc`, as in Coat check, and every stage has a `clippy` check.

**`c_char` has no sign you can count on.** C's `char` is signed on some targets and unsigned on others: Rust's `std::ffi::c_char` is `i8` on macOS and on x86-64 Linux, and `u8` on ARM Linux, which is what the app's container runs on an Apple Silicon Mac. Code that writes `i8` or `u8` where it means `c_char` builds on one and fails on the other with **E0308** "mismatched types". Always name `c_char`, and turn a `*const u8` into a `*const c_char` with `.cast::<c_char>()`.

**Miri.** Each stage has a `miri` check, which runs that stage's tests under Miri once the others pass, as in Coat check and Leaky tap. Where the pinned nightly isn't installed, the check shows as skipped with the command that installs it, `rustup toolchain install nightly-2026-12-23 --profile minimal --component miri,rust-src`, and the stage's other checks decide. Miri can't run most C functions, since it isn't running the C library, only Rust; it has its own versions of a few, including `strlen`, `malloc`, `free` and `memcpy`, and stops at the rest with "unsupported operation: can't call foreign function". The tests only call those few, so Miri runs every test here. Don't call any other C function from your code either: C's `strncpy` would work, and stop Miri.

<!-- stage: core -->
First, hand a phrase to C.

**C strings.** A C string is a pointer to bytes that end at the first NUL, a zero byte. C has no length to go with it: `strlen` finds the length by walking to the NUL. A Rust `String` is the other way round, with a length and no NUL, and it may hold a zero byte anywhere. `std::ffi::CString` is an owned C string: the bytes, a NUL on the end, and none in between. `CString::new(text)` makes one, and gives `Err(NulError)` if `text` has a NUL of its own, since C would read the string as ending there; `nul_position()` on the error says where. `as_ptr()` lends the `CString` to C as a `*const c_char`, and that pointer is only good for as long as the `CString` lives:

```rust
use std::ffi::{CString, c_char, c_int};

unsafe extern "C" {
    /// C's `int puts(const char *s)`: prints `s` and a newline.
    fn puts(s: *const c_char) -> c_int;
}

let label = CString::new("Fragile")?;        // Err(NulError) for "Frag\0ile"
// SAFETY: `label` is NUL-terminated and outlives the call.
unsafe { puts(label.as_ptr()) };
```

The block declares C functions by hand: names, argument types and return types, using `c_char`, `c_int` and the rest from `std::ffi`, with a C `size_t` as `usize`. Nothing checks the declaration against C. Calling one needs an `unsafe` block, or the build stops with **E0133** "call to unsafe function `ffi::strlen` is unsafe and requires unsafe block"; a 2021-style block without `unsafe` stops it with "extern blocks must be unsafe".

Write, in `src/ffi.rs`:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhraseError {
    InteriorNul { at: usize },
}

pub fn to_c(text: &str) -> Result<CString, PhraseError>
pub fn c_len(text: &str) -> Result<usize, PhraseError>
```

- `to_c` gives back `text` as a `CString`, or `InteriorNul` with the byte position of the first NUL in it.
- `c_len` is the length C's `strlen` gives for `text`, which is what the firmware uses to size its screen buffer. Declare `strlen` yourself, as `fn strlen(s: *const c_char) -> usize`, and call it on a pointer from `to_c`. A text `to_c` refuses gives the same `Err`.

```rust
assert_eq!(to_c("Tea\0for two"), Err(PhraseError::InteriorNul { at: 3 }));
assert_eq!(c_len("Danke schön"), Ok(12));
```

Until both exist, the tests stop with **E0432** "unresolved imports `l10_phrase_book::ffi::PhraseError`, `l10_phrase_book::ffi::c_len`, `l10_phrase_book::ffi::to_c`". Every test would pass with `text.len()` in place of `strlen`, so a `source` check looks for `strlen` in `src/ffi.rs`: asking C is the point. It only looks for the name, so it can't tell a call from a declaration, and neither can the tests; the call is yours to make.

One thing to watch for. A pointer taken from a `CString` that's dropped at the end of the statement points at freed memory by the time you use it. The compiler warns about the plainest case, which the `clippy` check makes an error:

```
error: this creates a dangling pointer because temporary `std::ffi::CString` is dropped at end of statement
   = help: bind the `std::ffi::CString` to a variable such that it outlives the pointer returned by `as_ptr`
   = note: a dangling pointer is safe, but dereferencing one is undefined behavior
```

If you see it, the tests may well pass anyway, or fail with the wrong length: reading freed memory is undefined behaviour, and it does whatever it happens to do. Miri reports it as "memory access failed: alloc... has been freed, so this pointer is dangling".

<!-- stage: stretch1 -->
Now the other direction. The translator's keyboard hands its text to Rust as a C string, and older keyboards send Latin-1, where é is the single byte `0xE9`, which is not UTF-8.

**Borrowed C strings.** `std::ffi::CStr` is to `CString` what `str` is to `String`: a borrowed C string. `unsafe { CStr::from_ptr(pointer) }` makes a `&CStr` from a pointer by walking to the NUL; it's `unsafe` because it can't check that the pointer is valid, points at a NUL-terminated string, or stays valid for as long as you use the `&CStr`. A `CStr` is just bytes. `to_str()` gives `Ok(&str)` if they're UTF-8 and `Err(Utf8Error)` if not, with `valid_up_to()` saying how many bytes from the start were good. `to_string_lossy()` never fails: it gives a `Cow<str>`, borrowing the bytes if they're UTF-8 and building a new `String` with U+FFFD, the replacement character, in place of each bad sequence if they aren't. `to_bytes()` gives the bytes without the NUL. Here's a barcode scanner's:

```rust
// SAFETY: the scanner's driver promises a NUL-terminated string that lives
// until the next scan.
let scanned: &CStr = unsafe { CStr::from_ptr(raw) };
let code: Cow<str> = scanned.to_string_lossy();
```

Write, adding a variant to `PhraseError`:

```rust
NotUtf8 { valid_up_to: usize },

pub unsafe fn from_c(text: *const c_char) -> Result<String, PhraseError>
pub unsafe fn from_c_lossy(text: *const c_char) -> String
```

- `from_c` gives back the text as a `String` if it's UTF-8, and `NotUtf8` with the count of good bytes if not.
- `from_c_lossy` gives back the text with U+FFFD in place of what isn't UTF-8.

Both are `unsafe fn`, since a caller who hands them a bad pointer gets undefined behaviour, so each needs a `# Safety` section saying what the caller must promise; without one, clippy stops with "unsafe function's docs are missing a `# Safety` section". Inside them, `CStr::from_ptr` still needs a block of its own: the 2024 edition warns "call to unsafe function `std::ffi::CStr::from_ptr` is unsafe and requires unsafe block", with the note "an unsafe function restricts its caller, but its body is safe by default".

```rust
// The keyboard sent b"Caf\xe9 au lait\0".
assert_eq!(unsafe { from_c(typed) }, Err(PhraseError::NotUtf8 { valid_up_to: 3 }));
assert_eq!(unsafe { from_c_lossy(typed) }, "Caf\u{FFFD} au lait");
```

The tests' text comes from C: `FromC::new(bytes)` in `tests/common/mod.rs` copies the bytes into memory from C's `malloc`, hands out a pointer to them, and gives them back with C's `free` when it's dropped. The memory is exactly as long as the bytes, so Miri reports any read past the NUL.

<!-- stage: stretch2 -->
So far Rust has called C. Now give the firmware a function it can call:

```c
int phrase_book_lookup(const char *language, const char *key, char *out, size_t out_len);
```

**Functions C can call.** An `extern "C" fn` uses C's calling convention, and `#[unsafe(no_mangle)]` exports it under its own name, where Rust would otherwise give it a mangled symbol nobody could guess. A C header declares it, and the linker joins the two by name. Here's a thermostat's:

```rust
/// Sets the target temperature, in tenths of a degree. Returns 0, or -1 if out of range.
#[unsafe(no_mangle)]
pub extern "C" fn thermostat_set(tenths: c_int) -> c_int {
    if !(50..=300).contains(&tenths) {
        return -1;
    }
    // ...
    0
}
```

Two rules come with it. C has no way to stop a Rust panic, so a panic that reaches the edge of an `extern "C" fn` aborts the whole program; the program calling you is the translator, and a phrase book that aborts it is a phrase book that switches the device off. And C has no `Option`: a pointer that might be missing is null, so every pointer has to be checked before it's read. A function that reads through its pointer arguments is an `unsafe extern "C" fn` with a `# Safety` section; a safe one stops clippy with "this public function might dereference a raw pointer but is not marked `unsafe`".

Write, in `src/ffi.rs`:

```rust
pub const PB_OK: c_int = 0;
pub const PB_NULL_POINTER: c_int = -1;
pub const PB_NOT_UTF8: c_int = -2;
pub const PB_UNKNOWN_PHRASE: c_int = -3;
pub const PB_TOO_SMALL: c_int = -4;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn phrase_book_lookup(
    language: *const c_char,
    key: *const c_char,
    out: *mut c_char,
    out_len: usize,
) -> c_int
```

- It looks up `key` in `language` in `PhraseBook::standard()`, and copies the phrase into `out`, with a NUL after it, and returns `PB_OK`.
- If any pointer is null it returns `PB_NULL_POINTER`; if the language or key isn't UTF-8, `PB_NOT_UTF8`; if there's no such phrase, `PB_UNKNOWN_PHRASE`; and if the phrase and its NUL don't fit in `out_len` bytes, `PB_TOO_SMALL`. Nothing is written to `out` unless it returns `PB_OK`.

`std::ptr::copy_nonoverlapping(from, to, count)` copies `count` values from one pointer to another, and `pointer.add(n).write(value)` writes one, as in Coat check.

The tests call it in three ways: by its Rust path; as a value of type `unsafe extern "C" fn(*const c_char, *const c_char, *mut c_char, usize) -> c_int`, which a Rust-ABI function doesn't fit, with **E0308** "expected "C" fn, found "Rust" fn"; and through a declaration of their own in an `unsafe extern "C"` block, as C would, which only links if the function is exported under its own name. Without `#[unsafe(no_mangle)]` the build stops at the linker: on macOS with `"_phrase_book_lookup", referenced from:` and `ld: symbol(s) not found for architecture arm64`, on Linux with "undefined reference to `phrase_book_lookup'". The 2021 spelling, `#[no_mangle]`, stops it with "unsafe attribute used without unsafe".

The tests pass their language and key as C string literals: `c"en"` is a `&'static CStr`, written like a string literal with a `c` in front (since Rust 1.77), and the compiler adds the NUL, so `c"en".as_ptr()` is exactly the pointer C would pass.

The calls a careless function can't survive are in files of their own, each with its own row: `tests/stretch2_errors.rs` for the unknown phrase, the key that isn't UTF-8 and the buffers that are too small, and `tests/stretch2_nulls.rs` for null pointers. When one of these goes wrong it doesn't fail an assertion: it ends the whole test program. The tests in that file that had already finished keep their result and the rest have none, and since a file's tests run side by side, that can be every one of them. The runner says so first:

```
The test run stopped before it finished: the test program crashed or was aborted, so some tests have no result.

These hadn't finished: an_unknown_phrase_is_reported, a_key_that_is_not_utf8_is_refused, a_buffer_too_small_is_refused.
```

Then comes what the program printed. A panic inside `phrase_book_lookup`, from an `unwrap`, say, or slicing past the end of `out`, shows your own panic message first, with your file and line (the number after the thread's name changes every run):

```
thread 'a_buffer_too_small_is_refused' (16885944) panicked at src/ffi.rs:146:5:
index out of bounds: the len is 12 but the index is 12
```

then a second panic from the standard library, "panic in a function that cannot unwind", with a long stack backtrace (always printed for this kind of panic), then "thread caused non-unwinding panic. aborting.", and last cargo's report that the test program ended with `(signal: 6, SIGABRT: process abort signal)`.

A null pointer is worse, because what happens to it is undefined behaviour. In a debug build, as the tests run, a null `out` that reaches `copy_nonoverlapping` is caught by one of the standard library's optional checks, which aborts the same way. Its panic line names a file in the standard library, not yours, and its message is:

```
unsafe precondition(s) violated: ptr::copy_nonoverlapping requires that both pointer arguments are aligned and non-null and the specified memory ranges do not overlap

This indicates a bug in the program. This Undefined Behavior check is optional, and cannot be relied on for safety.
```

A null language or key that reaches `CStr::from_ptr` has no such check, and on a Mac the program ends with `(signal: 11, SIGSEGV: invalid memory reference)`; it may end some other way elsewhere. Under Miri, either is reported by name.

<!-- stage: stretch3 -->
Last, strings that Rust hands to C to keep. The firmware wants a phrase it can hold on to, and it can't know how Rust allocated it, so whoever allocates a string has to be the one who frees it.

**Ownership across the boundary.** `CString::into_raw(text)` gives up a `CString` and hands back its pointer, as a `*mut c_char`: the bytes stay allocated, and nothing in Rust will free them. `unsafe { CString::from_raw(pointer) }` takes them back, and the `CString` frees them when it's dropped as usual. `from_raw` is only for a pointer that came from `into_raw`, once each: not for a string from C's `malloc`, which only C's `free` may free, and not twice. A parking meter's tickets:

```rust
#[unsafe(no_mangle)]
pub extern "C" fn meter_ticket() -> *mut c_char {
    CString::new("Bay 12, until 14:30").map_or(ptr::null_mut(), CString::into_raw)
}

/// # Safety
/// `ticket` is null, or from `meter_ticket` and not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn meter_ticket_free(ticket: *mut c_char) { /* ... */ }
```

Write three more exported functions:

```c
char *phrase_book_translate(const char *language, const char *key);
char *phrase_book_introduce(const char *language, const char *name);
void phrase_book_free_string(char *text);
```

- `phrase_book_translate` gives the phrase filed under `key` in `language`, from `PhraseBook::standard()`, as a new C string; and null if there's no such phrase, or either argument is null or not UTF-8.
- `phrase_book_introduce` does the same for `PhraseBook::introduce`: `phrase_book_introduce("fr", "Zoë")` is "Je m'appelle Zoë".
- `phrase_book_free_string` takes back a string either of them handed out, and frees it. Null does nothing, as with C's `free`.

Every function that hands a string out comes with one that takes it back, and its docs say which. Both of these use `phrase_book_free_string`, since both allocate the same way. The tests can't read your docs, so that part is taught, not checked.

The tests count bytes. `tests/stretch3.rs` installs a counting allocator, from `tests/counting/mod.rs`, which counts the bytes allocated and not yet freed on each test's own thread, so tests running side by side don't disturb each other's counts. A string handed out has to still be allocated when it arrives, and once it's given back, every byte has to be free. A free function that does nothing, or one that hands the pointer to C's `free`, fails the count; so does returning `as_ptr()` from a `CString` that's dropped on the way out.

The `miri` check runs `tests/stretch3_ownership.rs`, which hands strings out and gives them back with no counting allocator, so Miri sees Rust's own heap. It reports a string never given back as "memory leaked", and one given to C's `free` as "deallocating alloc..., which is Rust heap memory, using C heap deallocation operation".
