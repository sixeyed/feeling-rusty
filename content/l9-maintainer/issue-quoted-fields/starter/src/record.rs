//! One parsed row.

use std::ops::Index;

/// The fields of one row, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    fields: Vec<String>,
}

impl Record {
    pub(crate) fn new(fields: Vec<String>) -> Self {
        Record { fields }
    }

    /// The field at `index`, if the row is that long.
    pub fn get(&self, index: usize) -> Option<&str> {
        self.fields.get(index).map(String::as_str)
    }

    /// How many fields the row has.
    pub fn len(&self) -> usize {
        self.fields.len()
    }

    /// All the fields as a slice.
    pub fn fields(&self) -> &[String] {
        &self.fields
    }

    /// Iterates over the fields as string slices.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.fields.iter().map(String::as_str)
    }

    /// Gives up the fields.
    pub fn into_fields(self) -> Vec<String> {
        self.fields
    }
}

impl Index<usize> for Record {
    type Output = str;

    /// Panics if the row has no field at `index`; use [`Record::get`] to check.
    fn index(&self, index: usize) -> &str {
        &self.fields[index]
    }
}
