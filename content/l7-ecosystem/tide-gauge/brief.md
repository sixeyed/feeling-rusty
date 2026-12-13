The sailing club on Merrow Point has a tide gauge on its pier. Every so often it writes down the height of the water, one reading to a line, and the club wants a program that sums up a day's readings: high water, low water, and the range between them. You're writing it as a library with a thin `main.rs`, and the library never touches the process's own input, output, arguments or environment: whatever it reads from, writes to or looks up is passed in, so the tests can pass their own. The starter has a day's readings in `readings.txt` to try the program on once it runs.

<!-- stage: core -->
Until now, every value your code worked on came from a test. This stage reads text from outside the program, one line at a time.

The gauge's files look like this:

```text
# Merrow Point pier gauge, Monday 14 December 2026
# time, then the height of the water in metres above chart datum

00:00 2.95
01:00 3.88
```

The standard library's I/O is in `std::io`, and it is built on two traits. A type that implements `Read` is a source of bytes: a `File`, the program's standard input, a network connection, or a `Cursor`, which reads from a string or bytes in memory and is how the tests give you text. `BufRead` is a `Read` with a buffer behind it, which is what makes reading up to the next newline cheap; `Cursor` is one already, and `BufReader::new(reader)` makes one out of any `Read`. A function that takes `impl BufRead` can be handed any of them:

```rust
use std::io::{self, BufRead, Cursor};

/// The first line of a ship's log, newline and all.
fn first_line(mut log: impl BufRead) -> io::Result<String> {
    let mut line = String::new();
    log.read_line(&mut line)?;
    Ok(line)
}

first_line(Cursor::new("Wind SW 4\nSea moderate\n"))   // Ok("Wind SW 4\n")
```

`io::Result<T>` is `Result<T, io::Error>`, and almost everything in `std::io` returns one, because reading can fail: a file vanishes, a disk errors, bytes that should be text aren't. `BufRead` has three ways to get at the text: `read_line`, as above, which appends one line to a `String` you own and keeps its newline; `lines()`, an iterator whose items are each an `io::Result<String>` holding one line without its `\n` (or `\r\n`); and, from `Read`, `read_to_string`, which reads everything there is into one `String`.

Your own errors can be `io::Error`s too. `io::Error::new` takes an `io::ErrorKind`, which says what sort of failure it was, and a message:

```rust
return Err(io::Error::new(io::ErrorKind::InvalidData, format!("no wind on line {number}")));
```

The starter has `Reading`, and one function to write:

```rust
pub struct Reading { pub time: String, pub metres: f64 }   // Reading { time: "06:15".to_string(), metres: 3.10 }

pub fn read_readings(input: impl BufRead) -> io::Result<Vec<Reading>>
```

`read_readings` returns the readings in the order they come:

- A line that is empty, or only whitespace, is skipped, and so is a comment: a line whose first character other than whitespace is `#`.
- Any other line is a reading: a time and a height in metres, separated by whitespace, and nothing else. The time is kept as it's written; the height is an `f64`, and may be below zero.
- Any other line stops the reading with an error of kind `InvalidData` whose message gives its line number, counting every line from 1, blank lines and comments too: `line 4: expected a time and a height in metres, found "07:00 high"`.
- An error from the reader itself comes back from `read_readings` as it is.

A gauge's file can be long, and its readings can come down a cable that never stops, so `read_readings` holds on to nothing it doesn't need, and stops at a bad line without reading any further. Two tests check that last part with a reader that fails partway through: a `Cursor` chained to `LooseCable`, a reader in the test file that returns an error every time it's read. With a bad line before the failure, the bad line must be the error; with none, the reader's own error must be.

On the way you may meet:

- **E0599** "no method named `trim` found for enum `Result<T, E>` in the current scope" (or `split_whitespace`, or whichever `str` method you called first): each line arrives inside an `io::Result`. Its help suggests `l?.trim()`, which leads to **E0716** "temporary value dropped while borrowed" as soon as you use the trimmed text on a later line: the `String` the `?` gave you has nowhere to live.
- **E0277** "`?` couldn't convert the error to `std::io::Error`", with "the trait `From<ParseFloatError>` is not implemented for `std::io::Error`", if you put `?` after `parse()`. A failed parse isn't an I/O error until you make it one.

<!-- stage: stretch1 -->
Reading has a mirror image in `std::io`: the `Write` trait, for anything bytes can be written to. A `File` is one, so is the program's standard output, and so is a `Vec<u8>`, which keeps what's written in memory and is how the tests read your report. The `writeln!` macro is `println!` for any `Write`: it takes the writer first, and returns an `io::Result<()>`, since writing can fail too.

```rust
use std::io::{self, Write};

fn sign_in(visitors: &mut impl Write, name: &str) -> io::Result<()> {
    writeln!(visitors, "{name} signed in")
}

let mut book = Vec::new();
sign_in(&mut book, "Ada")?;                       // book holds the bytes of "Ada signed in\n"
```

Every `write` to a `File` is a request to the operating system, which is slow if each one is a few bytes. `BufWriter::new(writer)` wraps any writer in a buffer: what you write collects in memory, and goes on to the writer underneath when the buffer is full, when you call `flush()`, or when the `BufWriter` is dropped. Dropping it tries to pass on what's left, but if that fails, nothing hears about it: drop can't return an error.

The report gives heights in metres or in feet, so add this, with the derives the tests need:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Units { Metres, Feet }
```

and two functions:

```rust
pub fn write_report(readings: &[Reading], units: Units, out: &mut impl Write) -> io::Result<()>
pub fn save_report(readings: &[Reading], units: Units, path: &Path) -> io::Result<()>
```

`write_report` writes four lines to `out`: the number of readings, high water (the highest reading, with its time), low water (the lowest), and the range, which is high water less low water. Heights have two decimal places and the units' short name, `m` or `ft`. A foot is exactly 0.3048 metres.

```text
Readings: 6
High water: 4.79 m at 03:00
Low water: 0.71 m at 09:00
Range: 4.08 m
```

```text
Readings: 6
High water: 15.72 ft at 03:00
Low water: 2.33 ft at 09:00
Range: 13.39 ft
```

With no readings, the report is the first line, `Readings: 0`, and nothing else. If two readings tie for highest or lowest, either one will do. Whatever `out` is, `write_report` leaves nothing of the report waiting in it: by the time it returns `Ok`, everything has been passed on, and if passing it on failed, that is the `Err`. One test checks this by giving it a `BufWriter` around a `Vec<u8>` and looking at the `Vec` with `get_ref()` as soon as `write_report` returns.

`save_report` writes the same report to a new file at `path`, replacing any file that's already there. `File::create(path)`, in `std::fs`, opens a file for writing, making it if it isn't there and emptying it if it is. Give the file a `BufWriter`: the tests can't tell whether it has one, but without it every `writeln!` is a request to the operating system. A `Path`, from `std::path`, is to a path what `&str` is to text. `Path::new` makes one from a string: from a literal, `Path::new("monday.report")`, or from a `String` you have, `Path::new(&name)`, borrowing it as `&str` would. Stretch 3 does more with paths.

The tests for `save_report` need real files. Each makes a `Scratch`, a helper in `tests/common/mod.rs` that creates an empty folder of its own under the system's temporary folder and removes it, with everything in it, when the test ends. Its `folder()` is the folder's `&Path`, and its `write(name, contents)` writes a file there and returns the file's path as a `String`, the way a program's argument would arrive.

Until the new items exist the tests stop with **E0432** "unresolved imports `l7_tide_gauge::save_report`, `l7_tide_gauge::write_report`, `l7_tide_gauge::Units`". On the way you may meet:

- **E0405** "cannot find trait `Write` in this scope", until you import it: `writeln!` needs the trait in scope as well as the signature.
- **warning: unused `Result` that must be used**, on a `writeln!` with nothing after it. The help suggests `let _ = ...`, which throws the error away; the report should hand it on.
- **E0596** "cannot borrow `file` as mutable, as it is not declared as mutable", if you pass `&mut` a writer bound with plain `let`.

<!-- stage: stretch2 -->
Now the library becomes a program. It runs like this, reading a file, or standard input when the file is `-`:

```text
tide-gauge readings.txt
tide-gauge - < readings.txt
```

A program's command-line arguments come from `std::env::args()`, an iterator of `String`s. Its first item is the program itself, usually the path it was started by, such as `target/debug/tide-gauge`, and the arguments the user typed follow. (It panics if an argument isn't valid Unicode; `std::env::args_os` doesn't.) Standard input is `std::io::stdin()`, and its `lock()` gives a `StdinLock`, which is a `BufRead`; standard output is `std::io::stdout()`, and its `lock()` gives a `StdoutLock`, which is a `Write`.

Those are the real ones, and the tests can't use them: a test can't type into its own standard input, or read back what was printed. So the library takes all three as parameters, and only `main` knows where they really come from:

```rust
pub fn run(args: impl Iterator<Item = String>, stdin: impl BufRead, stdout: &mut impl Write) -> io::Result<()>
```

- `args` are the arguments as `std::env::args()` gives them, the program's name first. After the name there is one argument: the readings file to read, or `-` to read `stdin`.
- `run` reads the readings and writes the report on them, in metres, to `stdout`.
- With no argument, or more than one, it returns an error of kind `InvalidInput` whose message starts `usage: `, such as `usage: tide-gauge <readings file, or - for stdin>`.
- A file that can't be opened is an error of the same kind as the one `File::open` gave, with a message that names the file, such as `/tmp/sunday.txt: No such file or directory (os error 2)`. `File::open`'s own error doesn't say which file.
- Other errors, from reading or from a bad line, come back as they are. When `run` returns an error it has written nothing to `stdout`.

`File::open(path)` opens a file for reading, and a `File` is a `Read`, not a `BufRead`; core showed what to wrap it in. `io::Error::new` takes any `io::ErrorKind`, including one from another error's `kind()`.

Then `src/main.rs`, which is a stub for now, calls `run` with the real things. Here's the shape on a program that counts words, whose library has a `count_words` with the same three parameters:

```rust
use std::env;
use std::io;
use std::process::ExitCode;
use word_count::count_words;

fn main() -> ExitCode {
    let stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    match count_words(env::args(), stdin, &mut stdout) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("word-count: {error}");
            ExitCode::FAILURE
        }
    }
}
```

`main` can return an `ExitCode`, which tells whoever started the program whether it worked: a shell script, or `&&` in a terminal. `eprintln!` writes to standard error, so a message about what went wrong doesn't end up mixed into the report. The library is `l7_tide_gauge`, and `Cargo.toml` names the program `tide-gauge`.

Try it by hand. Anything after `--` goes to your program rather than to cargo:

```text
cargo run -- readings.txt
cargo run -- - < readings.txt
cat readings.txt | cargo run -- -
cargo run
```

The last prints the usage message and fails. On Windows PowerShell, `<` isn't supported, but `Get-Content readings.txt | cargo run -- -` pipes the file in.

Until `run` exists the tests stop with **E0432** "unresolved import `l7_tide_gauge::run`". On the way you may meet **E0308** "`if` and `else` have incompatible types", "expected type parameter `impl BufRead`, found `BufReader<File>`", if one variable is to hold either reader: `stdin` and a `BufReader<File>` are both `BufRead`, but they are different types.

<!-- stage: stretch3 -->
Some people at the club think in feet. The program takes its units from an *environment variable*, `GAUGE_UNITS`, which the shell passes to every program it starts:

```text
GAUGE_UNITS=feet cargo run -- readings.txt
```

In PowerShell, run `$env:GAUGE_UNITS = "feet"` first. `std::env::var(name)` reads one, and returns a `Result<String, VarError>`: an `Err` if the variable isn't set, or isn't valid Unicode.

The environment belongs to the whole process, and every test in a test file runs on a thread of the same process. A test that set `GAUGE_UNITS` would change it for every other test running beside it, so the library never reads the environment itself either. It takes a *lookup*, a function that answers for a variable's name, and `main` passes one that asks the real environment:

```rust
fn greeting(lookup: impl Fn(&str) -> Option<String>) -> String {
    lookup("CLUB_NAME").unwrap_or_else(|| "the club".to_string())
}

greeting(|name| std::env::var(name).ok())     // the real environment
greeting(|_| None)                            // one with nothing set
```

Add a function that chooses the units:

```rust
pub fn units(lookup: impl Fn(&str) -> Option<String>) -> io::Result<Units>
```

`units` asks `lookup` for `GAUGE_UNITS`. If it isn't set, the units are metres; `metres` and `feet` choose those; anything else is an error of kind `InvalidInput` whose message names the value, such as `GAUGE_UNITS must be metres or feet, not "fathoms"`.

The program also learns to save its report. A second argument, if there is one, is a folder that's there already, and the report goes into a file in it instead of to `stdout`, which gets one line saying where: `Saved reports/monday.report`. With no argument, or more than two, it's the usage error, and nothing is written to `stdout`. Standard input can be saved too: `-` with a folder saves `stdin.report` in it. The file's name comes from the input's:

```rust
pub fn report_path(input: &str, folder: &Path) -> PathBuf
```

```rust
report_path("data/monday.txt", Path::new("reports"))   // reports/monday.report
report_path("pier.north.txt", Path::new("reports"))    // reports/pier.north.report
report_path("monday", Path::new("reports"))            // reports/monday.report
report_path("-", Path::new("reports"))                 // reports/stdin.report
report_path("..", Path::new("reports"))                // reports/readings.report
```

It is the input's file name without its last extension, then `.report`, in the folder. Standard input is `stdin`, and an input with no file name, such as `..`, is `readings`.

Paths have a type of their own because a file name isn't always valid UTF-8, so it can't always be a `str`. `Path` is a borrowed path, like `&str`, and `PathBuf` is an owned one, like `String`. Their parts are `OsStr` and `OsString`, the operating system's kind of string, with the same borrowed-and-owned pairing. Here are the parts of a path, on a photo:

```rust
use std::path::{Path, PathBuf};

let photo = Path::new("trips/beach.day.jpg");
photo.file_name()                     // Some("beach.day.jpg"), an Option<&OsStr>
photo.file_stem()                     // Some("beach.day"): the name without its last extension
photo.extension()                     // Some("jpg")
photo.with_extension("png")           // trips/beach.day.png, a new PathBuf
Path::new("thumbs").join("beach.jpg") // thumbs/beach.jpg, a new PathBuf
photo.display()                       // something to put in a format string
```

`OsString` has a `push` that adds text to the end, as `String::push_str` does, and `.into()` turns a `&str` into an `OsString`.

Then the program itself:

```rust
pub fn run_with(args: impl Iterator<Item = String>, stdin: impl BufRead, stdout: &mut impl Write, lookup: impl Fn(&str) -> Option<String>) -> io::Result<()>
```

`run_with` is `run` with the environment from `lookup`: the units come from `units`, and a second argument saves the report as above. `run` keeps its signature and the stretch 2 tests still call it, so it becomes `run_with` with an environment that has nothing set. `main` calls `run_with` with the real environment.

Until the new functions exist the tests stop with **E0432** "unresolved imports `l7_tide_gauge::report_path`, `l7_tide_gauge::run_with`, `l7_tide_gauge::units`", whose help, "a similar name exists in the module (notice the capitalization)", points at `Units`, which isn't what's missing. On the way you may meet:

- **E0308** "mismatched types", "expected `String`, found `&str`", if you `match` the lookup's `Option<String>` against `Some("feet")`. The help suggests `.as_str()`, which an `Option` doesn't have: **E0599** "no method named `as_str` found for enum `Option<T>` in the current scope".
- **E0277** "`Path` doesn't implement `std::fmt::Display`", if you put a path straight into `writeln!`. The note says what to call.
