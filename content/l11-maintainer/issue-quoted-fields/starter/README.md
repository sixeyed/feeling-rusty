# sepval

A small, dependency-free reader and writer for delimiter-separated text: CSV, TSV and their relatives.

```rust
use sepval::{Dialect, Reader};
use std::fs::File;

let file = File::open("orders.csv")?;
for record in Reader::new(file) {
    let record = record?;
    println!("{} ordered {}", &record[0], &record[1]);
}

// Tab-separated, with padding around fields dropped:
let dialect = Dialect::tsv().trim(true);
let records = sepval::parse_str_with("a \t b\n", dialect)?;
```

## What it understands

- Fields are separated by a delimiter (`,` by default) and records by `\n` or `\r\n`.
- A field may be wrapped in quotes (`"` by default). Inside quotes, delimiters and line breaks are ordinary text.
- To put a quote inside a quoted field, double it: `"say ""hi"""` is the text `say "hi"`.
- A quote in the middle of an unquoted field is just a quote: `5" nail`.
- Blank lines are skipped.
- With `Dialect::trim(true)`, spaces and tabs around unquoted fields are dropped. Quoted fields are never trimmed.

Malformed input is an `Error::Syntax` carrying the line number: an unclosed quote, or text straight after a closing quote (`"a"b`).

## Reading

`Reader::new` takes anything that implements `std::io::Read`: a file, a socket, a `&[u8]`. It does its own buffering, so there is no need to wrap the source in a `BufReader`, and memory use does not grow with the size of the input. `Reader::with_capacity` sets the buffer size (the default is 8 KiB); it is there for tuning and has no effect on what is parsed.

`Reader` is an iterator of `Result<Record, Error>`. `sepval::parse_str` is a shortcut for text that is already in memory.

## Writing

`Writer::write_record` takes any iterator of string-like fields and quotes only those that need it, so what is written always reads back the same.

## Layout

| File | What is in it |
| --- | --- |
| `src/reader.rs` | `Reader`: the parsing state machine |
| `src/input.rs` | the read buffer underneath `Reader` |
| `src/dialect.rs` | `Dialect` |
| `src/record.rs` | `Record` |
| `src/writer.rs` | `Writer` |
| `src/error.rs` | `Error` and `SyntaxError` |
| `tests/` | integration tests, one file per area |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Changes are listed in [CHANGELOG.md](CHANGELOG.md).
