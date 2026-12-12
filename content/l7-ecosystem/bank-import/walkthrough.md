<!-- stage: core -->
The four sentences become four variants, and the values that were in each sentence become fields.

```rust
// src/lib.rs
use std::io::{self, BufRead};
use thiserror::Error;

/// Every way an import can fail.
#[derive(Debug, Error)]
pub enum ImportError {
    #[error("could not read the statement")]
    Io(io::Error),

    #[error("the statement has no ACCOUNT line")]
    MissingAccount,

    #[error("line {line}: expected 3 fields, found {found}")]
    WrongFields { line: usize, found: usize },

    #[error("line {line}: \"{text}\" is not an amount in pence")]
    BadAmount { line: usize, text: String },
}

// in import
let line = line.map_err(ImportError::Io)?;
// ...
let named = text
    .strip_prefix("ACCOUNT ")
    .ok_or(ImportError::MissingAccount)?;

// in parse_transaction
if fields.len() != 3 {
    return Err(ImportError::WrongFields { line, found: fields.len() });
}
let pence = fields[2].parse().map_err(|_| ImportError::BadAmount {
    line,
    text: fields[2].to_string(),
})?;
```

The derive writes what you wrote by hand in Settings loader: an `impl Display` that writes each variant's message, and an `impl std::error::Error`. thiserror's documentation promises that the result is the same as the hand-written impls, and that switching between the two isn't a breaking change: thiserror doesn't appear in your public API, so callers don't need it as a dependency.

`map_err(ImportError::Io)` works because a tuple variant is also a function, here one from `io::Error` to `ImportError`. `ok_or` turns the `Option` from `strip_prefix` into a `Result` with the error you give it.

The variants follow what a caller might do differently. A program that imports from a network share would retry after `Io` and not after `BadAmount`; an editor would jump to `line`. That's why the line is a field and the message is built from it, not the other way round: a caller can read a field, and nobody should have to parse a message. It's also why `text` is a `String` and not a `&str` borrowed from the line: an error that owns its data can outlive the input, be returned from anywhere, and go in a box.

A single `Other(String)` variant would have compiled too, and left callers reading sentences. A library that expects to add failures later can do as `ParseIntError` does: a struct with a `kind()` method, whose `IntErrorKind` is marked so that every caller's `match` has to allow for variants it hasn't seen. Level 8 comes back to that.

For now the two failures that had a cause lose it: the `ParseIntError` is dropped by `|_|`, and the `io::Error` is in `Io`, where only code that knows to match on `Io` can find it.

<!-- stage: stretch1 -->
Two attributes, one new field, and core's `map_err` on the reader's error goes.

```rust
#[derive(Debug, Error)]
pub enum ImportError {
    #[error("could not read the statement")]
    Io(#[from] io::Error),

    // MissingAccount and WrongFields as before

    #[error("line {line}: \"{text}\" is not an amount in pence")]
    BadAmount {
        line: usize,
        text: String,
        #[source]
        cause: ParseIntError,
    },
}

// in import
let line = line?;

// in parse_transaction
let pence = fields[2].parse().map_err(|cause| ImportError::BadAmount {
    line,
    text: fields[2].to_string(),
    cause,
})?;
```

`#[from]` generates two things: `impl From<io::Error> for ImportError`, which builds `Io`, and a `source()` that returns the field. `#[source]` generates only the second. `BadAmount` can't have `#[from]`, because a `From<ParseIntError>` would have to invent a line number and a text; thiserror refuses with "deriving From requires no fields other than source and backtrace". It's also a decision you'd want to make at each `?` rather than once for the whole crate: a statement that later had a `ParseIntError` from a date would want a variant of its own, and one `From` impl can only pick one. A field named `source` would have needed no attribute.

The messages don't mention their causes, and now that matters. Anything that prints a chain, as stretch 2 will, prints each link's message in turn. A message of `"line {line}: \"{text}\" is not an amount in pence: {cause}"` would print the `ParseIntError`'s text twice.

`#[error(transparent)]` is the other attribute you'll see on wrapping variants. It sends both `Display` and `source()` straight through to the field: the variant's message is the `io::Error`'s own, and its source is the `io::Error`'s source, not the `io::Error`. That suits a variant that adds nothing of its own, such as an "anything else" variant, but here it would take the reader's error out of the chain as a link, and the tests would fail on both the message and the source.

<!-- stage: stretch2 -->
Each `map_err` becomes context, and the signature tells `?` to build `anyhow::Error`s.

```rust
// src/program.rs
use anyhow::Context;

pub fn run(args: impl Iterator<Item = String>, stdout: &mut impl Write) -> anyhow::Result<()> {
    let paths: Vec<String> = args.skip(1).collect();
    let mut statements: Vec<(&str, Statement)> = Vec::new();
    for path in &paths {
        let file = File::open(path).with_context(|| format!("opening {path}"))?;
        let statement =
            import(BufReader::new(file)).with_context(|| format!("importing {path}"))?;
        statements.push((path, statement));
    }

    for (path, statement) in &statements {
        writeln!(stdout, /* the summary line, as before */)
            .context("writing the summary")?;
    }
    stdout.flush().context("writing the summary")
}
```

```rust
// src/main.rs
eprintln!("bank-import: {err:#}");
```

`with_context` wraps the error in a new one whose message is yours and whose source is the original, so a bad statement's chain is three links: `importing statements/broken.txt`, the `ImportError`, and its `ParseIntError`. `{:#}` prints them joined with `: `, which is the starter's sentence again, but now a program can still find the `ImportError` in it. In Tide gauge you put a file's name into an error by building a new `io::Error`; context does it for any error, without changing what the error is. `context` suits a fixed message; `with_context` saves building one with `format!` on every call that succeeds. Underneath, the anyhow docs describe `anyhow::Error` as working much like `Box<dyn Error>`, except that the error must be `Send`, `Sync` and `'static`, a backtrace is always available, and it's one pointer wide instead of two.

The tests walk `chain()` rather than reading `{:#}`. The anyhow docs describe `{}` as exactly the outermost error's own `Display`, and `chain()` as the chain itself; `{:#}` is "anyhow's default formatting of causes", and a test that depends on a crate's formatting can break when the crate changes it.

`anyhow!("importing {path}: {e}")` would print the same and lose the chain: the error is a message again. And `import` stays on `ImportError`. An `anyhow::Error` in its signature would make every caller downcast to find out what went wrong, and the compiler couldn't tell them when a new kind of failure appeared. The library's callers are code; the program's reader is a person.

<!-- stage: stretch3 -->
Two rules in `run`, and one function that decides by type.

```rust
use anyhow::{bail, ensure, Context};

pub fn run(args: impl Iterator<Item = String>, stdout: &mut impl Write) -> anyhow::Result<()> {
    let paths: Vec<String> = args.skip(1).collect();
    if paths.is_empty() {
        bail!("usage: bank-import <statement file>...");
    }

    let mut statements: Vec<(&str, Statement)> = Vec::new();
    for path in &paths {
        // open and import, as before
        if let Some((_, first)) = statements.first() {
            ensure!(
                statement.account == first.account,
                "{path} is for account {}, not {}",
                statement.account,
                first.account
            );
        }
        statements.push((path, statement));
    }
    // the summary, as before
}

pub fn exit_code(err: &anyhow::Error) -> u8 {
    match err.downcast_ref::<ImportError>() {
        Some(ImportError::Io(_)) => 3,
        Some(_) => 2,
        None if err.is::<io::Error>() => 3,
        None => 1,
    }
}
```

```rust
// src/main.rs
Err(err) => {
    eprintln!("bank-import: {err:#}");
    ExitCode::from(exit_code(&err))
}
```

anyhow documents `bail!(...)` as equivalent to `return Err(anyhow!(...))`, and `ensure!(cond, ...)` as `if !cond { return Err(anyhow!(...)); }`. Neither rule is the library's business: `import` sees one statement, and another of the bank's programs may well want two accounts at once. Nobody matches on either rule's error, so a message is all they need, and `exit_code` finds them by elimination.

`downcast_ref::<ImportError>()` finds the error under `importing ...`, because anyhow's context keeps the error it was given downcastable. It doesn't look into sources, though: for an `anyhow::Error` made from `ImportError::Io`, `downcast_ref::<io::Error>()` is `None`, which is why `Io` is matched by name. `err.chain().any(|cause| cause.is::<io::Error>())` is the other way to write that test, and also finds an `io::Error` any future variant wraps.

Exit codes above 1 are a convention between a program and the scripts that run it. Some programs use the BSD `sysexits.h` numbers, such as 65 for bad data and 74 for an I/O error. If a script needed to tell the usage error from the account error, that would be the time for a small error type of the program's own: `bail!` takes an error value as well as a message.
