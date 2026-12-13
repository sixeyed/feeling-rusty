//! The record reader: a small state machine over the input bytes.

use crate::dialect::Dialect;
use crate::error::{Error, SyntaxError};
use crate::input::Input;
use crate::record::Record;
use std::io::Read;

/// Size of the read buffer unless [`Reader::with_capacity`] says otherwise.
pub const DEFAULT_CAPACITY: usize = 8 * 1024;

/// Where the parser is within the current field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Nothing of the field has been seen yet.
    FieldStart,
    /// Inside a field that did not start with a quote.
    Unquoted,
    /// Inside a quoted field, before its closing quote.
    Quoted,
    /// Just after the closing quote of a quoted field.
    QuoteClosed,
}

/// Reads records from any [`Read`].
///
/// ```
/// use sepval::Reader;
///
/// let data = "id,name\n1,Ana\n2,Bo\n";
/// let names: Vec<String> = Reader::new(data.as_bytes())
///     .skip(1)
///     .map(|record| record.unwrap()[1].to_string())
///     .collect();
/// assert_eq!(names, ["Ana", "Bo"]);
/// ```
pub struct Reader<R> {
    input: Input<R>,
    dialect: Dialect,
    /// Line breaks consumed so far.
    line: u64,
    /// Bytes of the field being read.
    field: Vec<u8>,
    /// Finished fields of the record being read.
    fields: Vec<String>,
    /// Whether the field being read was quoted, so `trim` leaves it alone.
    field_quoted: bool,
    finished: bool,
}

impl<R: Read> Reader<R> {
    /// Reads CSV from `source`.
    pub fn new(source: R) -> Self {
        Self::with_dialect(source, Dialect::default())
    }

    /// Reads `source` using `dialect`.
    pub fn with_dialect(source: R, dialect: Dialect) -> Self {
        Self::with_capacity(DEFAULT_CAPACITY, source, dialect)
    }

    /// Reads `source` through a buffer of `capacity` bytes.
    ///
    /// The capacity only affects how often the source is asked for more
    /// data. It never limits how long a field or a record may be.
    pub fn with_capacity(capacity: usize, source: R, dialect: Dialect) -> Self {
        Reader {
            input: Input::new(source, capacity),
            dialect,
            line: 0,
            field: Vec::new(),
            fields: Vec::new(),
            field_quoted: false,
            finished: false,
        }
    }

    /// The number of the line the reader is on, counting from 1.
    pub fn line(&self) -> u64 {
        self.line + 1
    }

    /// Reads the next record, or `None` at the end of the input.
    ///
    /// Blank lines are skipped. After an error the reader is finished.
    pub fn read_record(&mut self) -> Result<Option<Record>, Error> {
        if self.finished {
            return Ok(None);
        }
        let outcome = self.scan_record();
        if !matches!(outcome, Ok(Some(_))) {
            self.finished = true;
        }
        outcome
    }

    fn scan_record(&mut self) -> Result<Option<Record>, Error> {
        let Dialect {
            delimiter,
            quote,
            trim,
        } = self.dialect;
        let mut state = State::FieldStart;

        loop {
            let Some(byte) = self.input.next()? else {
                return match state {
                    State::Quoted => Err(self.syntax(SyntaxError::UnterminatedQuote)),
                    State::FieldStart if self.fields.is_empty() => Ok(None),
                    _ => self.finish_record().map(Some),
                };
            };

            match state {
                State::FieldStart => match byte {
                    b if b == quote => {
                        self.field_quoted = true;
                        state = State::Quoted;
                    }
                    b if b == delimiter => state = self.next_field()?,
                    b'\n' => {
                        if !self.fields.is_empty() {
                            // A trailing delimiter: the last field is empty.
                            return self.finish_line();
                        }
                        self.line += 1;
                    }
                    b'\r' => {}
                    b' ' | b'\t' if trim => {}
                    b => {
                        self.field.push(b);
                        state = State::Unquoted;
                    }
                },

                State::Unquoted => match byte {
                    b if b == delimiter => state = self.next_field()?,
                    b'\n' => {
                        if self.field.last() == Some(&b'\r') {
                            self.field.pop();
                        }
                        return self.finish_line();
                    }
                    b => self.field.push(b),
                },

                State::Quoted => match byte {
                    b if b == quote => {
                        // Two quotes in a row are one literal quote;
                        // a single quote closes the field.
                        if self.input.peek()? == Some(quote) {
                            self.input.skip();
                            self.field.push(quote);
                        } else {
                            state = State::QuoteClosed;
                        }
                    }
                    b'\n' => {
                        self.line += 1;
                        self.field.push(b'\n');
                    }
                    b => self.field.push(b),
                },

                State::QuoteClosed => match byte {
                    b if b == delimiter => state = self.next_field()?,
                    b'\n' => return self.finish_line(),
                    b'\r' => {}
                    b' ' | b'\t' if trim => {}
                    b => return Err(self.syntax(SyntaxError::TextAfterQuote(b as char))),
                },
            }
        }
    }

    /// Stores the bytes collected so far as a finished field and clears the
    /// per-field state, whichever way the field ended.
    fn end_field(&mut self) -> Result<(), Error> {
        let mut bytes = self.field.as_slice();
        if self.dialect.trim && !self.field_quoted {
            while let [rest @ .., b' ' | b'\t'] = bytes {
                bytes = rest;
            }
        }
        let text = match std::str::from_utf8(bytes) {
            Ok(text) => text.to_string(),
            Err(_) => return Err(self.syntax(SyntaxError::InvalidUtf8)),
        };
        self.fields.push(text);
        self.field.clear();
        self.field_quoted = false;
        Ok(())
    }

    /// Ends the current field and gets ready for the next one in the record.
    fn next_field(&mut self) -> Result<State, Error> {
        self.end_field()?;
        Ok(State::FieldStart)
    }

    /// Ends the current field and hands over the completed record.
    fn finish_record(&mut self) -> Result<Record, Error> {
        self.end_field()?;
        Ok(Record::new(std::mem::take(&mut self.fields)))
    }

    /// Ends the record at a line break.
    fn finish_line(&mut self) -> Result<Option<Record>, Error> {
        let record = self.finish_record()?;
        self.line += 1;
        Ok(Some(record))
    }

    fn syntax(&self, kind: SyntaxError) -> Error {
        Error::Syntax {
            line: self.line(),
            kind,
        }
    }
}

impl<R: Read> Iterator for Reader<R> {
    type Item = Result<Record, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        self.read_record().transpose()
    }
}
