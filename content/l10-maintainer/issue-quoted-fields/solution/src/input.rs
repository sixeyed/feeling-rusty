//! Buffered, byte-at-a-time access to the source.
//!
//! `Reader` used to slurp the whole input into memory. Since 0.4.0 it reads
//! through this fixed-size buffer instead, so memory use no longer grows
//! with the size of the file.

use std::io::{self, Read};

pub(crate) struct Input<R> {
    source: R,
    buffer: Box<[u8]>,
    /// Index of the next unread byte in `buffer`.
    pos: usize,
    /// Number of valid bytes in `buffer`.
    len: usize,
}

impl<R: Read> Input<R> {
    pub(crate) fn new(source: R, capacity: usize) -> Self {
        Input {
            source,
            buffer: vec![0; capacity.max(1)].into_boxed_slice(),
            pos: 0,
            len: 0,
        }
    }

    /// Takes the next byte, or `None` at the end of the input.
    pub(crate) fn next(&mut self) -> io::Result<Option<u8>> {
        let byte = self.peek()?;
        if byte.is_some() {
            self.pos += 1;
        }
        Ok(byte)
    }

    /// Looks at the next byte without taking it, or `None` at the end of the
    /// input.
    ///
    /// The next byte may not have been read from the source yet, so this
    /// refills the buffer when everything in it has been consumed.
    pub(crate) fn peek(&mut self) -> io::Result<Option<u8>> {
        if self.pos == self.len && !self.fill()? {
            return Ok(None);
        }
        Ok(Some(self.buffer[self.pos]))
    }

    /// Discards the byte that `peek` just returned.
    pub(crate) fn skip(&mut self) {
        self.pos += 1;
    }

    /// Refills the buffer. Returns `false` when the source has run dry.
    fn fill(&mut self) -> io::Result<bool> {
        loop {
            match self.source.read(&mut self.buffer) {
                Ok(0) => return Ok(false),
                Ok(count) => {
                    self.pos = 0;
                    self.len = count;
                    return Ok(true);
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yields_every_byte_then_none() {
        let mut input = Input::new(&b"abc"[..], 16);
        assert_eq!(input.next().unwrap(), Some(b'a'));
        assert_eq!(input.next().unwrap(), Some(b'b'));
        assert_eq!(input.next().unwrap(), Some(b'c'));
        assert_eq!(input.next().unwrap(), None);
        assert_eq!(input.next().unwrap(), None);
    }

    #[test]
    fn refills_when_the_buffer_is_smaller_than_the_input() {
        let mut input = Input::new(&b"hello world"[..], 4);
        let mut seen = Vec::new();
        while let Some(byte) = input.next().unwrap() {
            seen.push(byte);
        }
        assert_eq!(seen, b"hello world");
    }

    #[test]
    fn peek_does_not_consume() {
        let mut input = Input::new(&b"xyz"[..], 16);
        assert_eq!(input.next().unwrap(), Some(b'x'));
        assert_eq!(input.peek().unwrap(), Some(b'y'));
        assert_eq!(input.peek().unwrap(), Some(b'y'));
        input.skip();
        assert_eq!(input.next().unwrap(), Some(b'z'));
        assert_eq!(input.peek().unwrap(), None);
    }

    #[test]
    fn peek_sees_past_the_end_of_the_buffer() {
        let mut input = Input::new(&b"abcd"[..], 2);
        assert_eq!(input.next().unwrap(), Some(b'a'));
        assert_eq!(input.next().unwrap(), Some(b'b'));
        // The buffer is used up, but the source is not.
        assert_eq!(input.peek().unwrap(), Some(b'c'));
        assert_eq!(input.next().unwrap(), Some(b'c'));
        assert_eq!(input.next().unwrap(), Some(b'd'));
        assert_eq!(input.peek().unwrap(), None);
    }
}
