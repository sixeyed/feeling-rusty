<!-- stage: core -->
One loop over the numbered lines, and a helper that turns a line's text into a reading or nothing.

```rust
pub fn read_readings(input: impl BufRead) -> io::Result<Vec<Reading>> {
    let mut readings = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let line = line?;
        let text = line.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        let reading = parse_reading(text).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "line {}: expected a time and a height in metres, found \"{text}\"",
                    index + 1
                ),
            )
        })?;
        readings.push(reading);
    }
    Ok(readings)
}

/// A time and a height, separated by whitespace, and nothing else.
fn parse_reading(text: &str) -> Option<Reading> {
    let mut fields = text.split_whitespace();
    let time = fields.next()?;
    let metres = fields.next()?.parse().ok()?;
    if fields.next().is_some() {
        return None;
    }
    Some(Reading { time: time.to_string(), metres })
}
```

`lines()` is the lesson. It reads one line from the buffer each time the loop asks, so the function holds one line at a time, and a bad line ends it before it asks the reader for anything more. (`BufReader` reads in blocks, so some bytes after the bad line may already be in its buffer, but nothing more is requested.) `read_to_string` followed by `str::lines` gives the same readings for a good file, but it reads everything first: a file bigger than memory, or a cable that never stops, and it never gets to the first line. The test with `LooseCable` tells them apart, because reading on past the bad line meets the failing reader first.

`let line = line?;` matters as much. `lines().flatten()` or `map_while(Result::ok)` compiles and passes the happy tests, and silently drops whatever the reader said went wrong, along with every line after it: a short report and no error. `?` hands the reader's `io::Error` back unchanged, and the test for that checks its kind and its message.

The `let line` is there for a reason, too: `line.trim()` borrows from the `String`, so the `String` needs a name for as long as `text` is in use, which is what E0716 was about.

`parse_reading` returns `Option` so that `?` can bail out at each of its three ways to fail, and `.ok()` turns the parse's `Result` into an `Option`, dropping the `ParseFloatError`: the message the brief asks for says more about the line than "invalid float literal" would. `ok_or_else` turns the `None` into the `io::Error`, and the closure only runs on a bad line. Lines number from 1 and `enumerate` from 0, hence `index + 1`.

`lines()` takes care of Windows files: it strips `\r\n` as well as `\n`. A line that isn't valid UTF-8 comes out as an `Err` of kind `InvalidData`, which `?` passes on.

<!-- stage: stretch1 -->
`Units` knows its conversion and its short name, and `write_report` finds high and low water, writes four lines, and flushes.

```rust
impl Units {
    fn convert(self, metres: f64) -> f64 {
        match self {
            Units::Metres => metres,
            Units::Feet => metres / 0.3048,
        }
    }

    fn symbol(self) -> &'static str {
        match self {
            Units::Metres => "m",
            Units::Feet => "ft",
        }
    }
}

pub fn write_report(readings: &[Reading], units: Units, out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "Readings: {}", readings.len())?;
    if let (Some(high), Some(low)) = (highest(readings), lowest(readings)) {
        let symbol = units.symbol();
        let high_height = units.convert(high.metres);
        let low_height = units.convert(low.metres);
        writeln!(out, "High water: {high_height:.2} {symbol} at {}", high.time)?;
        writeln!(out, "Low water: {low_height:.2} {symbol} at {}", low.time)?;
        writeln!(out, "Range: {:.2} {symbol}", high_height - low_height)?;
    }
    out.flush()
}

fn highest(readings: &[Reading]) -> Option<&Reading> {
    readings
        .iter()
        .reduce(|best, next| if next.metres > best.metres { next } else { best })
}

// lowest is the same with <

pub fn save_report(readings: &[Reading], units: Units, path: &Path) -> io::Result<()> {
    let mut file = BufWriter::new(File::create(path)?);
    write_report(readings, units, &mut file)
}
```

`f64` is only `PartialOrd`, because `NaN` isn't less than, equal to or greater than anything, so `max` and `min` won't take heights. `reduce` with `>` keeps the earlier of two equal readings; `max_by(|a, b| a.metres.total_cmp(&b.metres))` works too, and keeps the later.

The `flush` at the end is why `save_report` is two lines. `File` has no buffer of its own, so without the `BufWriter` each `writeln!` would be at least one request to the operating system. With it, the report sits in memory until something passes it on, and the `BufWriter` test shows `write_report` returning with the report still in the buffer if nothing does. Dropping the `BufWriter` at the end of `save_report` would write it out too, but the std docs say plainly that any error on drop is ignored: a full disk would leave a short file and an `Ok`. `flush()` returns that error, and it's `write_report`'s last expression, so it goes back to the caller.

Some code leaves the flushing to whoever owns the buffer, as `std::io::copy` does. Either way works if it's written down; this report flushes because it doesn't know what it's been given. `BufWriter::into_inner` is another way to flush and check, handing back the writer underneath.

`File::create` empties a file that's already there. To add to one instead, `OpenOptions::new().append(true).open(path)`.

<!-- stage: stretch2 -->
`run` settles its arguments, finds its readings, and writes; `main` is the only code that knows the real ones.

```rust
pub fn run(
    args: impl Iterator<Item = String>,
    stdin: impl BufRead,
    stdout: &mut impl Write,
) -> io::Result<()> {
    let args: Vec<String> = args.skip(1).collect();
    let [input] = args.as_slice() else {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE));
    };
    let readings = if input == "-" {
        read_readings(stdin)?
    } else {
        let file = File::open(input)
            .map_err(|error| io::Error::new(error.kind(), format!("{input}: {error}")))?;
        read_readings(BufReader::new(file))?
    };
    write_report(&readings, Units::Metres, stdout)
}
```

```rust
// src/main.rs
fn main() -> ExitCode {
    let stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    match run(env::args(), stdin, &mut stdout) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tide-gauge: {error}");
            ExitCode::FAILURE
        }
    }
}
```

`skip(1)` passes over the program's name. `USAGE` is a `const` holding the usage message. Forget it, and `tide-gauge readings.txt` tries to read a file called `target/debug/tide-gauge`; the docs for `env::args` add that the first item is only "traditionally" the program's path, and may not be there at all. The slice pattern checks the count and names the argument in one step.

The `if` calls `read_readings` twice, once per branch, and that is what dodges E0308: `read_readings` is generic, so each call is made for its own reader type, and each branch gives back the same `Vec<Reading>`. The other way is `let reader: Box<dyn BufRead> = ...`, Level 5's trait objects, with one call after the `if`. Both are fine.

`File::open`'s error for a missing file is "No such file or directory (os error 2)", which doesn't say which file, so `map_err` makes a new error of the same kind with the name in front. A caller that matches on `ErrorKind::NotFound` still can.

Nothing is printed until every reading has been read, so a bad line on the last line of a file leaves `stdout` empty. Errors go to standard error through `eprintln!`, and `ExitCode::FAILURE` lets a script see that it failed. `main` could return `io::Result<()>` instead, which also exits with a failure, but it prints the error with `{:?}`: `Error: Custom { kind: InvalidInput, error: "usage: ..." }`.

<!-- stage: stretch3 -->
The lookup comes in as a parameter, `report_path` builds a name and puts it in a folder, and `run` becomes `run_with` with nothing set.

```rust
pub fn units(lookup: impl Fn(&str) -> Option<String>) -> io::Result<Units> {
    match lookup("GAUGE_UNITS").as_deref() {
        None | Some("metres") => Ok(Units::Metres),
        Some("feet") => Ok(Units::Feet),
        Some(other) => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("GAUGE_UNITS must be metres or feet, not \"{other}\""),
        )),
    }
}

pub fn report_path(input: &str, folder: &Path) -> PathBuf {
    let mut name = if input == "-" {
        "stdin".into()
    } else {
        Path::new(input)
            .file_stem()
            .unwrap_or("readings".as_ref())
            .to_os_string()
    };
    name.push(".report");
    folder.join(name)
}

pub fn run(args: impl Iterator<Item = String>, stdin: impl BufRead, stdout: &mut impl Write) -> io::Result<()> {
    run_with(args, stdin, stdout, |_| None)
}

// in run_with, after stretch 2's work on the input:
let (input, folder) = match args.as_slice() {
    [input] => (input, None),
    [input, folder] => (input, Some(Path::new(folder))),
    _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE)),
};
let units = units(lookup)?;
// ... the readings, as in stretch 2, then:
match folder {
    Some(folder) => {
        let path = report_path(input, folder);
        save_report(&readings, units, &path)?;
        writeln!(stdout, "Saved {}", path.display())?;
        stdout.flush()
    }
    None => write_report(&readings, units, stdout),
}
```

`main` passes `|name| env::var(name).ok()`. `.ok()` folds "not set" and "not Unicode" into `None`; a program that wanted to complain about the second could match on `VarError` instead. Calling `env::var` inside `units` would pass a test with nothing set, and fail the one where the lookup says `feet`, because the process's environment doesn't. `std::env::set_var` exists, but it changes the variable for every test running beside it, and it is an `unsafe` function, which 2024-edition code has to call in an `unsafe` block: on most systems other than Windows, another thread reading the environment at the same moment is undefined behaviour.

`with_extension("report")` replaces whatever is after the last dot, so `reports/pier.north` would become `reports/pier.report`; the stem is built into a name first instead. `Path::with_added_extension`, new in Rust 1.91, adds an extension without replacing one, and `folder.join(stem).with_added_extension("report")` is the same answer. `join` adds a part to a path; if the part is itself an absolute path, such as `/tmp`, it replaces the path instead, which can't happen here because a file stem has no separators. `display()` is how a path goes into a format string, since it might not be UTF-8; the docs warn that it "may perform lossy conversion, depending on the platform".
