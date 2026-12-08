An application reads its settings from text, one `key = value` line each. The loader in `src/lib.rs` works, and it does errors the way Paint mixer taught: an enum, `SettingsError`, with a variant for every way a load can fail and a `From` impl for each standard error it wraps, so `?` converts them. Your job is to swap that enum for `Box<dyn Error>`, find out what the swap buys and what it costs, and then decide, in code, where each kind of error belongs. There are no files: the tests pass the settings in as strings.

The settings and the text they're read from:

```rust
pub struct Settings {
    pub workers: u32,    // 1 to 64; default 4
    pub timeout: u32,    // seconds, 1 to 300; default 30
    pub verbose: bool,   // default false
}
```

```text
# the live server
workers = 8
timeout = 120
verbose = true
```

Spaces around keys and values don't matter, blank lines and lines starting with `#` are skipped, a setting that isn't given keeps its default, and if a key appears twice the later line wins. The loader stops at the first line that fails.

<!-- stage: core -->
The standard library's error types all implement one trait, `std::error::Error`, and so can any type of yours (that's the next stage). A `Box<dyn Error>` is a trait object, exactly like Spam filter's `Box<dyn Rule>`: an owned pointer to some value whose type implements `Error`, and which type isn't known until the program runs. So one `Box<dyn Error>` can hold a `ParseIntError`, a `ParseBoolError`, or anything else that is an error.

`?` calls `From::from` on an error before it returns it, as Paint mixer showed. The standard library has a blanket impl, like the one that gave `Into` to every type with a `From` in Paint mixer, that converts *every* error type into a box:

```rust
impl<'a, E: Error + 'a> From<E> for Box<dyn Error + 'a>
```

(The `'a`s let the box hold an error that borrows something; with none written it is `'static`, as in Spam filter.) There are two more that turn a message into an error: `From<&str>` and `From<String>`. So with `Box<dyn Error>` as the error type, `?` takes any error, and `.into()` turns any message into one. Here are both on something that isn't a setting:

```rust
use std::error::Error;

fn shelf(label: &str) -> Result<u32, Box<dyn Error>> {
    if label.is_empty() {
        return Err("a blank label".into());    // a &str, boxed by into()
    }
    let shelf: u32 = label.parse()?;          // a ParseIntError, boxed by ?
    Ok(shelf)
}
```

`format!` makes a `String`, and that converts the same way.

Change the loader's error type to `Box<dyn Error>`, the private `number` helper's too, and remove `SettingsError` and its `From` impls: once every function boxes, they have no job left. Its `Display` impl goes with it, but not its messages. Each failure keeps exactly the message it has now:

```rust
pub fn load(text: &str) -> Result<Settings, Box<dyn Error>>
pub fn apply_line(settings: &mut Settings, line: &str) -> Result<(), Box<dyn Error>>
```

- `load` reads every line, starting from `Settings::default()`.
- `apply_line` applies one line to `settings`. A blank line or a comment changes nothing and is `Ok(())`.

```rust
load("workers = 8\ntimeout=120")      // Ok(Settings { workers: 8, timeout: 120, verbose: false })
load("verbose true")                  // Err: no '=' in "verbose true"
load("colour = blue")                 // Err: unknown setting "colour"
load("verbose = yes")                 // Err: provided string was not `true` or `false`
load("timeout = 900")                 // Err: timeout must be from 1 to 300, not 900
load("workers = lots")                // Err: invalid digit found in string
```

The messages for `verbose = yes` and `workers = lots` are the standard errors' own: the enum's `Display` printed the wrapped error as it was, and a boxed `ParseBoolError` or `ParseIntError` prints the same.

**The core tests don't compile against the starter**: they bind the results to the new types, and against the enum you get **E0308** "mismatched types", "expected `Result<Settings, Box<dyn Error>>`, found `Result<Settings, SettingsError>`". This stage is also checked by a look at `src/lib.rs`, which must not contain `enum` once you're done, because the box now does the enum's job.

Here is the first cost. `Box<dyn Error>` has no `PartialEq`, because two values of unknown types can't be compared, so a test can't `assert_eq!` on the error any more. The tests compare messages instead, with `err.to_string()`; for a bad number they only check that there is an error.

Change the signatures first. The errors you'll meet, in order:

- **E0277** "`?` couldn't convert the error: `SettingsError: std::error::Error` is not satisfied", once for each `?` on a `SettingsError`, with the note "`SettingsError` needs to implement `std::error::Error`". Don't take that route: it keeps the enum, which is what this stage removes.
- **E0308** "mismatched types", "expected `Box<dyn Error>`, found `SettingsError`", at `return Err(SettingsError::UnknownKey(...))`.
- Once you're building messages, **E0308** "expected `Box<dyn Error>`, found `String`" if you return `Err(format!(...))` as it is. Its help, "call `Into::into` on this expression to convert `String` into `Box<dyn std::error::Error>`", is right.

<!-- stage: stretch1 -->
Core turned every failure into a message. That's fine for printing, but code that wants the numbers back, like the allowed range, would have to pick them out of a sentence. And a bad number now prints "invalid digit found in string" without saying which setting it was. Two failures deserve types of their own.

The trait they need to implement is short:

```rust
pub trait Error: Debug + Display {
    fn source(&self) -> Option<&(dyn Error + 'static)> { None }
    // and a few more you can leave alone, all with defaults
}
```

`Debug` and `Display` are supertraits, as `Display` was of Museum labels' `Label`: an error is something you can print for a user and for a programmer. Every method has a default, so for most errors the impl is empty. `source` is the one to write when your error was caused by another error: it lends that error out, so the reader can follow the chain from what went wrong to why. Here are both forms, on something that isn't a setting:

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct Jammed {
    tray: u32,
}

impl fmt::Display for Jammed {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "tray {} is jammed", self.tray)
    }
}

impl Error for Jammed {}

impl Error for PrintFailed {        // a struct that holds the Jammed that caused it
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        // the error behind this one
    }
}
```

Add these two types to `src/lib.rs`, with every field public so the tests can build them, and make each an `Error`:

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct OutOfRange {
    pub key: String,
    pub value: u32,
    pub min: u32,
    pub max: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BadNumber {
    pub key: String,
    pub cause: ParseIntError,
}
```

- `OutOfRange` is a number that was read but isn't allowed. Its message is the one the loader gives now, `timeout must be from 1 to 300, not 900`. Nothing caused it, so it has no source.
- `BadNumber` is a value that couldn't be read as a number. Its message is `workers is not a valid number`, with its own key, and its source is the `ParseIntError` that says why. The message doesn't repeat the cause's: whoever prints the error can follow the chain.

Then make the loader use them: a number out of range is an `OutOfRange`, and a number that doesn't parse is a `BadNumber`. The other failures stay as they are.

```rust
let err = load("workers = lots").unwrap_err();
err.to_string()                          // "workers is not a valid number"
err.source().unwrap().to_string()        // "invalid digit found in string"
load("timeout = 900").unwrap_err().source()   // None
```

`source` is a method of the `Error` trait, so calling it needs `use std::error::Error;`, as calling `from_str` needed `FromStr` in Paint mixer; the tests have that line. They walk each error's chain to the end, and check every message on the way.

Until the types exist the tests stop with **E0432** "unresolved imports `l5_settings_loader::BadNumber`, `l5_settings_loader::OutOfRange`". The errors you may meet after that:

- **E0277** if a type goes in the box before it implements `Error`: "the trait bound `OutOfRange: std::error::Error` is not satisfied", with "required for the cast from `Box<OutOfRange>` to `Box<dyn std::error::Error>`" after `Box::new`; "`?` couldn't convert the error: `BadNumber: std::error::Error` is not satisfied" after `?`; or "the trait bound `OutOfRange: Into<Box<dyn std::error::Error>>` is not satisfied" after `.into()`.
- **E0277** "`OutOfRange` doesn't implement `std::fmt::Display`" or "`BadNumber` doesn't implement `Debug`", at the `impl Error`, if a supertrait is missing.
- "`impl` item signature doesn't match `trait` item signature", with no code, if `source` returns `Option<&dyn Error>`. Copy the `+ 'static` from the trait: it says the error behind this one holds no borrowed data, apart from `'static` data, which the next stage puts to use.

The stage is done when the tests pass: both types fit in a box, and a bad number's chain ends at the `ParseIntError`.

<!-- stage: stretch2 -->
Work in `src/stretch2.rs`. In Spam filter, once a rule was in a `Box<dyn Rule>` its type was gone: you could call `Rule`'s methods, and nothing else. `dyn Error` is different. The standard library lets you ask a boxed error what it really is, with two methods on `dyn Error + 'static`:

- `err.is::<T>()` is `true` if the error is a `T`.
- `err.downcast_ref::<T>()` is `Some(&T)` if the error is a `T`, so you can read its fields, and `None` if it isn't.

Both work on a `Box<dyn Error>`, which derefs to the error inside, and on a `&(dyn Error + 'static)`. Here is the second one on the printer's error:

```rust
if let Some(jam) = err.downcast_ref::<Jammed>() {
    // jam is a &Jammed: read jam.tray
}
```

Getting a type back only works for types that hold no borrowed references, apart from `'static` ones, and that is what the `+ 'static` says. A `Box<dyn Error>` already means `Box<dyn Error + 'static>`, as Spam filter's `Box<dyn Rule>` did. A plain `&dyn Error` parameter doesn't, and calling `downcast_ref` on one gives **E0521** "borrowed data escapes outside of function", with "argument requires that `'1` must outlive `'static`".

Write two functions:

```rust
pub fn load_or_default(text: &str) -> Result<Settings, Box<dyn Error>>
pub fn advice(err: &(dyn Error + 'static)) -> String
```

- `load_or_default` reads settings like `load`, but a number out of range isn't fatal: that line is skipped, so the setting keeps the value it had, and loading carries on. Any other error stops it, as `load` does.
- `advice` is what the settings screen tells the user to do. For an `OutOfRange`, `set timeout to a number from 1 to 300`, with its own key and range. For a `BadNumber`, `set workers to a whole number`, with its own key. For anything else, the error's own message.

```rust
load_or_default("workers = 8\ntimeout = 900")   // Ok: workers 8, timeout still 30
load_or_default("timeout = 900\nworkers = lots")   // Err: workers is not a valid number
let err = load("workers = 100").unwrap_err();
advice(&*err)                                    // "set workers to a number from 1 to 64"
advice(&OutOfRange { key: String::from("retries"), value: 12, min: 0, max: 5 })
                                                 // "set retries to a number from 0 to 5"
```

`&*err` is Pocket calculator's `*` on a box, borrowed: a reference to the error inside. The tests also hand `advice` an error type of their own whose message is exactly an `OutOfRange`'s, and expect that message back, so telling the kinds apart by reading the message fails.

Until the functions exist the tests stop with **E0432** "unresolved imports `l5_settings_loader::stretch2::advice`, `l5_settings_loader::stretch2::load_or_default`".

The stage is done when the tests pass: the two functions go by the error's type, never its message.

<!-- stage: stretch3 -->
Work in `src/stretch3.rs`, not `lib.rs`: core's check still looks in `lib.rs` for `enum`. The usual advice is that an application can box its errors and a library shouldn't, at least not in what it hands to its callers. An application mostly prints an error and stops. A library's callers want to `match` on what went wrong, and to be told by the compiler when something new can go wrong. Inside a crate, boxing is still convenient. This stage puts both in one crate: a public way in that returns a precise enum, built on the boxing internals you already have.

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum LoadError {
    OutOfRange(OutOfRange),
    BadNumber(BadNumber),
    BadFlag(ParseBoolError),
    Other(String),     // anything else, with its message
}

impl From<Box<dyn Error>> for LoadError

pub fn read_settings(text: &str) -> Result<Settings, LoadError>
```

- `LoadError::from` is the boundary. It turns a boxed error into the variant for its type, and anything it doesn't recognise into `Other`, keeping the message. The messages core made with `format!` and `into()` are boxed as a type the standard library doesn't name, so they can only ever be `Other`.
- `read_settings` loads settings with `load` and gives back a `LoadError`. `load` and `apply_line` keep boxing; in a real crate they would be private, and only `read_settings` and `LoadError` would be public.

```rust
read_settings("timeout = 900")   // Err(LoadError::OutOfRange(OutOfRange { key: "timeout", value: 900, min: 1, max: 300 }))
read_settings("verbose = yes")   // Err(LoadError::BadFlag(..))
read_settings("colour = blue")   // Err(LoadError::Other("unknown setting \"colour\""))
let boxed: Box<dyn Error> = "the disk is on fire".into();
LoadError::from(boxed)           // LoadError::Other("the disk is on fire")
```

`downcast_ref` lends you the error, so to keep it you'd clone it, which is why the two types derive `Clone`. A box you own can be downcast by value instead, with no copy:

```rust
match err.downcast::<Jammed>() {
    Ok(jam) => { /* jam is a Box<Jammed> */ }
    Err(err) => { /* not a Jammed: the same box, given back */ }
}
```

`downcast` takes the `Box<dyn Error>` and returns `Result<Box<T>, Box<dyn Error>>`. Either way is fine here.

Until the enum and the function exist the tests stop with **E0432** "unresolved imports `l5_settings_loader::stretch3::read_settings`, `l5_settings_loader::stretch3::LoadError`". Errors you may meet after that:

- **E0277** "`?` couldn't convert the error to `LoadError`", labelled "the trait `From<Box<dyn std::error::Error>>` is not implemented for `LoadError`", if `read_settings` uses `?` before the `From` impl exists.
- **E0308** "mismatched types", "expected `OutOfRange`, found `Box<OutOfRange>`", if a downcast box goes straight into a variant. Its help, "consider unboxing the value", is right.

The stage is done when the tests pass: a caller can `match` on every kind of failure again, and the compiler checks that match.
