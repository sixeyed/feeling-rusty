//! What flavour of delimited text is being read or written.

/// The delimiter, the quote character and whether to trim.
///
/// ```
/// use sepval::Dialect;
///
/// let pipes = Dialect::new().delimiter(b'|').trim(true);
/// let records = sepval::parse_str_with("a | b\n", pipes).unwrap();
/// assert_eq!(records[0].fields(), ["a", "b"]);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dialect {
    pub(crate) delimiter: u8,
    pub(crate) quote: u8,
    pub(crate) trim: bool,
}

impl Default for Dialect {
    /// Comma-separated, double-quoted, nothing trimmed.
    fn default() -> Self {
        Dialect {
            delimiter: b',',
            quote: b'"',
            trim: false,
        }
    }
}

impl Dialect {
    /// The default dialect: CSV.
    pub fn new() -> Self {
        Self::default()
    }

    /// Tab-separated values.
    pub fn tsv() -> Self {
        Self::default().delimiter(b'\t')
    }

    /// Sets the byte that separates fields.
    pub fn delimiter(mut self, delimiter: u8) -> Self {
        self.delimiter = delimiter;
        self
    }

    /// Sets the byte that opens and closes a quoted field.
    pub fn quote(mut self, quote: u8) -> Self {
        self.quote = quote;
        self
    }

    /// When on, spaces and tabs around *unquoted* fields are dropped.
    /// Quoted fields always keep exactly what is between the quotes.
    pub fn trim(mut self, trim: bool) -> Self {
        self.trim = trim;
        self
    }
}
