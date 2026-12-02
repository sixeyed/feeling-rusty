//! Writing records back out.

use crate::dialect::Dialect;
use std::io::{self, Write};

/// Writes records to any [`Write`], quoting only the fields that need it.
///
/// ```
/// use sepval::Writer;
///
/// let mut writer = Writer::new(Vec::new());
/// writer.write_record(["Ana", "tea, no sugar"]).unwrap();
/// assert_eq!(writer.into_inner(), b"Ana,\"tea, no sugar\"\n");
/// ```
pub struct Writer<W> {
    sink: W,
    dialect: Dialect,
}

impl<W: Write> Writer<W> {
    /// Writes CSV to `sink`.
    pub fn new(sink: W) -> Self {
        Self::with_dialect(sink, Dialect::default())
    }

    /// Writes to `sink` using `dialect`.
    pub fn with_dialect(sink: W, dialect: Dialect) -> Self {
        Writer { sink, dialect }
    }

    /// Writes one record followed by a line feed.
    pub fn write_record<I, S>(&mut self, fields: I) -> io::Result<()>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        for (index, field) in fields.into_iter().enumerate() {
            if index > 0 {
                self.sink.write_all(&[self.dialect.delimiter])?;
            }
            self.write_field(field.as_ref())?;
        }
        self.sink.write_all(b"\n")
    }

    /// Flushes the sink.
    pub fn flush(&mut self) -> io::Result<()> {
        self.sink.flush()
    }

    /// Gives back the sink.
    pub fn into_inner(self) -> W {
        self.sink
    }

    fn write_field(&mut self, field: &str) -> io::Result<()> {
        if !self.needs_quotes(field) {
            return self.sink.write_all(field.as_bytes());
        }
        let quote = self.dialect.quote;
        self.sink.write_all(&[quote])?;
        for &byte in field.as_bytes() {
            if byte == quote {
                self.sink.write_all(&[quote])?;
            }
            self.sink.write_all(&[byte])?;
        }
        self.sink.write_all(&[quote])
    }

    /// A field is quoted if writing it bare would change how it reads back.
    fn needs_quotes(&self, field: &str) -> bool {
        if field.is_empty() {
            return false;
        }
        let bytes = field.as_bytes();
        let special = |byte: &u8| {
            *byte == self.dialect.delimiter
                || *byte == self.dialect.quote
                || *byte == b'\n'
                || *byte == b'\r'
        };
        let padded = |byte: Option<&u8>| matches!(byte, Some(b' ' | b'\t'));
        bytes.iter().any(special) || padded(bytes.first()) || padded(bytes.last())
    }
}
