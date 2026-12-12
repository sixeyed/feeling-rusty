Fernhollow Bank sends its customers' statements as text files, and its importer reads them. The crate has two parts: a library, whose `import` reads one statement and is used by every program the bank has that deals with statements, and `bank-import`, a program that summarises the statements it's given. Both report every failure as a `String`. A person reading the message is well served; code that wants to know *what* went wrong has to pick it out of a sentence. This challenge gives the library an error type its callers can match on, and the program errors that say where things went wrong without losing why.

These are the first crates in the course from outside the standard library. `Cargo.toml` already lists them, `thiserror` and `anyhow`, so the first build downloads and compiles them, which takes a few seconds once. Until your code uses each one, cargo warns **warning: unused dependency `anyhow`** (and the same for `thiserror`); that's cargo, not the compiler, telling you a dependency isn't pulling its weight yet. The `statements` folder has four statements to try the program on.

<!-- stage: core -->
A statement looks like this:

```text
# Fernhollow Bank, current account, December 2026
ACCOUNT 40-12-07 31415926

2026-12-01,Corner Shop,-1250
2026-12-03,Salary,215000
```

Blank lines and lines starting with `#` are skipped. The first other line is the `ACCOUNT` line, and every line after it is a transaction: a date, a payee and an amount in pence, separated by commas. Money in is positive, money out negative. Lines are numbered from 1, counting every line. The library has:

```rust
pub struct Transaction { pub date: String, pub payee: String, pub pence: i64 }
pub struct Statement { pub account: String, pub transactions: Vec<Transaction> }

pub fn import(input: impl BufRead) -> Result<Statement, String>
```

and `import` can fail in four ways, each a sentence made with `format!`: the reader fails, the `ACCOUNT` line isn't where it should be (or isn't there at all), a transaction isn't three fields, or an amount isn't a whole number of pence.

In Settings loader you wrote an error type by hand: a `Display` impl with a `match` over the variants, and an empty `impl Error`. `thiserror` writes both for you, from a *derive macro*, `#[derive(Error)]`, and an `#[error("...")]` attribute on each variant that gives its message. Here's the shape on a library's lending desk:

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LoanError {
    #[error("there's no book with the code {0}")]
    UnknownBook(String),

    #[error("{title} is out until {due}")]
    OnLoan { title: String, due: String },

    #[error("the card has expired")]
    CardExpired,
}
```

In a message, `{title}` is the variant's field called `title`, and `{0}` is a tuple variant's first field; anything `format!` can do with a value, such as `{0:?}`, works too. The derive implements `std::error::Error`, which needs `Debug` as well, so derive both. `use thiserror::Error;` brings in the derive macro, which shares its name with the trait.

Give the library this error type, and make `import` return it:

```rust
pub enum ImportError {
    Io(io::Error),                              // the reader failed, with the reader's error
    MissingAccount,
    WrongFields { line: usize, found: usize },  // found: how many fields the line has
    BadAmount { line: usize, text: String },    // text: the amount as written, without spaces round it
}

pub fn import(input: impl BufRead) -> Result<Statement, ImportError>
```

The tests name it `l7_bank_import::ImportError`. Its messages are the starter's, without the cause's own text that the starter glues on the end with `: {e}`. A message says what this error is; stretch 1 deals with what caused it.

| Variant | Message |
|---|---|
| `Io` | `could not read the statement` |
| `MissingAccount` | `the statement has no ACCOUNT line` |
| `WrongFields` | `line 7: expected 3 fields, found 2` |
| `BadAmount` | `line 7: "3.20" is not an amount in pence` |

An `io::Error` can't be compared with `==`, so `ImportError` can't derive `PartialEq`, and the tests `match` on what `import` returns and read the fields. One test reads from a reader that fails: a `Cursor` chained to `DroppedLine`, a reader in the test file whose every read is an error.

`src/program.rs` is the `bank-import` program's code, and it calls `import`. It turns errors into text with `format!`, so it carries on compiling with your enum; stretch 2 is its turn.

Until `ImportError` exists the tests stop with **E0432** "unresolved import `l7_bank_import::ImportError`", "no `ImportError` in the root". On the way you may meet:

- "cannot find derive macro `Error` in this scope" and "cannot find attribute `error` in this scope", without `use thiserror::Error;`.
- "missing #[error("...")] display attribute", on a variant with no message.
- **E0277** "`ImportError` doesn't implement `Debug`".
- **E0277** "`?` couldn't convert the error to `ImportError`", with "the trait `From<std::io::Error>` is not implemented for `ImportError`", where a line from the reader is checked with `?`. Nothing says how an `io::Error` becomes an `ImportError` yet, so for now, put it in the `Io` variant yourself before the `?`.

<!-- stage: stretch1 -->
Core kept the `io::Error` in `Io`, and threw the `ParseIntError` away. Neither is any use to code that only sees an `Error`: `source()`, the method Settings loader wrote by hand, says what caused an error, and both variants answer `None`. Code that prints the whole chain prints one link, and the cause is gone.

`thiserror` writes `source` from two attributes on a field:

```rust
#[derive(Debug, Error)]
pub enum LoanError {
    #[error("could not reach the catalogue")]
    Catalogue(#[from] io::Error),

    #[error("{text:?} is not a book code")]
    BadCode {
        text: String,
        #[source]
        cause: ParseIntError,
    },
}
```

- `#[source]` makes `source()` return that field.
- `#[from]` does that too, and also writes `impl From<io::Error> for LoanError`, so `?` on an `io::Error` converts it into `LoanError::Catalogue` by itself. The `From` impl has only the `io::Error` to build the variant from, so `#[from]` is refused on a variant with other fields to fill in.
- A field named `source` is the source with no attribute at all.

Make the causes reachable:

- An `io::Error` converts into `ImportError::Io`, with `ImportError::from` and with `?`, and `Io`'s source is the `io::Error` itself.
- `BadAmount` gains a third field that holds the `ParseIntError`, called whatever you like, and that is its source. `line` and `text` stay.
- `MissingAccount` and `WrongFields` have nothing behind them, so no source.
- Every message stays as it is.

```rust
let err = import(Cursor::new("ACCOUNT 40-12-07 31415926\n2026-12-05,Bakery,3.20\n")).unwrap_err();
err.to_string()       // "line 2: \"3.20\" is not an amount in pence"
err.source()          // Some: the ParseIntError, whose kind() is IntErrorKind::InvalidDigit
```

The tests call `source()`, which needs `use std::error::Error;`, and check what they find with `downcast_ref`, as Settings loader did. They never read a standard error's text, which belongs to the standard library and can differ between systems. A `ParseIntError` says why in a way that doesn't change: `kind()` returns an `IntErrorKind`, such as `InvalidDigit` or `PosOverflow` for a number too big for its type.

Until `From` exists the tests stop with **E0277** "`?` couldn't convert the error to `ImportError`", "the trait `From<std::io::Error>` is not implemented for `ImportError`", and **E0308** "mismatched types", "expected `ImportError`, found `Error`", at `ImportError::from(...)`: the only `From` an `ImportError` has so far is the one every type has, from itself. Its help, "try wrapping the expression in `l7_bank_import::ImportError::Io`", compiles but isn't the conversion the test is asking for. On the way you may meet:

- "deriving From requires no fields other than source and backtrace", from `#[from]` on a field of a variant with other fields.
- **E0559** "variant `ImportError::BadAmount` has no field named `cause`" (or whatever you called it), building the variant before the field exists.

<!-- stage: stretch2 -->
Now the program. `src/program.rs` has `run`, and `src/main.rs` calls it with the real arguments and standard output:

```rust
pub fn run(args: impl Iterator<Item = String>, stdout: &mut impl Write) -> Result<(), String>
```

`args` are as `std::env::args()` gives them, the program's name first. Each argument after it is a statement file. `run` opens and imports each one, and once they've all imported it writes a line about each to `stdout`:

```text
statements/december.txt: account 40-12-07 31415926, 4 transactions, in £2150.00, out £91.50
statements/january.txt: account 40-12-07 31415926, 3 transactions, in £2150.00, out £21.25
```

It stops at the first failure, having written nothing, and the failure is a sentence: `importing statements/broken.txt: line 6: "12.50" is not an amount in pence: invalid digit found in string`. It reads well, and it's all there is: whether the file was missing or which line was wrong is now only words.

A program like this one has a person reading its errors, and rarely any code that matches on them, so an enum of its own is more than it needs. `anyhow` gives it one error type for everything, `anyhow::Error`, which holds any error, as a `Box<dyn Error>` does, as long as the error is `Send`, `Sync` and `'static`. `anyhow::Result<T>` is `Result<T, anyhow::Error>`, and `?` converts any such error into one. What it adds is *context*: a message wrapped round an error, which becomes the error's new outermost link while the original stays in the chain behind it. Here's the shape in a recipe program:

```rust
use anyhow::Context;
use std::fs;

fn load_recipe(path: &str) -> anyhow::Result<Recipe> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {path}"))?;
    let recipe = parse_recipe(&text).context("the recipe isn't in the club's format")?;
    Ok(recipe)
}
```

`context` and `with_context` are methods of the trait `anyhow::Context`, which has to be in scope, on any `Result` whose error type can go in an `anyhow::Error`. `with_context` takes a closure, so the message is only made if there's an error to put it on.

An `anyhow::Error` prints in three ways. `{}` prints the outermost message only. `{:#}` prints the whole chain on one line, outermost first, separated by `: `. `{:?}` prints the outermost message, then the rest under "Caused by:", one to a line, then a backtrace if the environment variable `RUST_BACKTRACE` or `RUST_LIB_BACKTRACE` asks for one; it's what you see when `main` returns an error. And `err.chain()` is an iterator over the chain: the error itself first, then each source in turn, each a `&(dyn Error + 'static)`.

Change `run` to:

```rust
pub fn run(args: impl Iterator<Item = String>, stdout: &mut impl Write) -> anyhow::Result<()>
```

The summary doesn't change, and nor does stopping at the first failure. Each failure keeps the starter's words for its outermost message, with the path as it was given, and the error that caused it next in the chain:

| Failure | Outermost message | Next in the chain |
|---|---|---|
| A file won't open | `opening statements/february.txt` | the `io::Error` from opening it |
| A statement won't import | `importing statements/broken.txt` | the `ImportError`, and after it, its own source if it has one |
| The summary can't be written | `writing the summary` | the `io::Error` from writing |

So `{:#}` prints the same sentence the starter did. The tests walk `chain()`: they compare your outermost messages, and check the type of each link after it, never a standard error's text. They write their statements into a folder of their own with `Scratch`, Tide gauge's helper, in `tests/common/mod.rs`, and one hands `run` `FullDisk`, a writer in the test file whose every write fails. `import` still returns `ImportError`; the core tests make sure of it.

`main` prints the error with `{}`, which is now only the outermost message. Make it print the whole chain, then try it:

```text
cargo run -- statements/december.txt statements/broken.txt
```

Until `run` returns an `anyhow::Result` the tests stop with **E0308** "mismatched types", "expected `Result<(), Error>`, found `Result<(), String>`", and **E0599** "`String` is not an iterator": the tests call `chain()` on the error, and on a `String` the compiler goes looking for `Iterator::chain`. On the way you may meet:

- **E0277** "`?` couldn't convert the error: `String: std::error::Error` is not satisfied", with "required for `anyhow::Error` to implement `From<String>`", where a `map_err` still makes a sentence: a `String` isn't an error.
- **E0599** "no method named `with_context` found for enum `Result<T, E>` in the current scope", with the help "trait `Context` which provides `with_context` is implemented but not in scope; perhaps you want to import it".

<!-- stage: stretch3 -->
The program gets two rules, and an exit code that tells a script what kind of thing went wrong.

Errors that are only a message are common in a program, and `anyhow` has two macros that return one:

```rust
use anyhow::{bail, ensure};

fn book_table(guests: u32, seats: u32) -> anyhow::Result<Table> {
    if guests == 0 {
        bail!("a table for nobody");
    }
    ensure!(guests <= seats, "{guests} guests won't fit at {seats} seats");
    // ...
}
```

`bail!(...)` is `return Err(anyhow!(...))`, and `ensure!(condition, ...)` is `if !condition { return Err(anyhow!(...)); }`. `anyhow!` makes an `anyhow::Error` from a message written the way `format!` takes it, or from an error value. Both macros need the function to return an `anyhow::Result`, and both need importing, or a path, as in `anyhow::bail!`. `ensure!` with no message makes one from the condition, in `anyhow`'s own words, which may change between versions.

The rules:

- With no statement files, `run` fails with the message `usage: bank-import <statement file>...`.
- Every statement must be for the same account as the first. At the first one that isn't, `run` fails with `statements/savings.txt is for account 40-12-07 27182818, not 40-12-07 31415926`: that file's path, its account, then the first statement's account.

Neither has anything behind it in the chain, and neither writes anything. Then add:

```rust
pub fn exit_code(err: &anyhow::Error) -> u8
```

`exit_code` takes an error from `run` and says what the program's exit code should be:

| Code | When |
|---|---|
| 2 | a statement isn't in the bank's format |
| 3 | reading or writing failed: a file that won't open, a read that fails inside `import`, a summary that can't be written |
| 1 | anything else, including the two new rules |

An `anyhow::Error` can be asked what it holds, as a `Box<dyn Error>` could in Settings loader: `err.downcast_ref::<T>()` is `Some(&T)` if it holds a `T`, and `err.is::<T>()` is `true`. Context doesn't get in the way: once context is on an error of type `E`, `downcast_ref::<E>()` still finds it. What it looks at is the error the `anyhow::Error` was made from, under its context, not that error's own sources; `chain()` is what reaches those.

Most of the tests run `run` and give `exit_code` the error it returns. One builds an error the way `run` would, with `anyhow::Error::from(...)`, which makes an `anyhow::Error` from any error, and `.context(...)`, which an `anyhow::Error` has as a method of its own.

Then `main` returns the code: `ExitCode::from(code)` makes an `ExitCode` from a `u8`. Try each code by hand with the files in `statements`; `echo $?` prints the last one, or `$LASTEXITCODE` in PowerShell.

Until `exit_code` exists the tests stop with **E0432** "unresolved import `l7_bank_import::program::exit_code`". On the way you may meet "cannot find macro `bail` in this scope" (or `ensure`), without an import.
