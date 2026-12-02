# Changelog

All notable changes to sepval are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
semantic versioning.

## [Unreleased]

### Added

- `Record::is_empty`, to go with `Record::len`.

### Fixed

- A doubled quote (`""`) inside a quoted field is no longer rejected with "unexpected `"` after closing quote" when the two quote characters happen to fall either side of a read-buffer boundary. This affected large inputs and sources that deliver data in small pieces, and was introduced in 0.4.0 (#87).
- With `Dialect::trim` on, the first field of a row is now trimmed even when the previous row ended with a quoted field.

## [0.4.2] - 2026-09-14

### Fixed

- `Writer` now quotes fields that begin or end with a space or tab, so they survive being read back with `trim` on.

## [0.4.1] - 2026-08-03

### Fixed

- A blank line with a CRLF ending is skipped like any other blank line; it used to come back as a record with one empty field.

## [0.4.0] - 2026-07-20

### Added

- `Dialect::trim` to drop spaces and tabs around unquoted fields.
- `Reader::with_capacity` to choose the size of the read buffer.

### Changed

- `Reader` now reads its source in fixed-size chunks (8 KiB by default). It used to load the whole input into memory before parsing, which was a problem for large files.
- `Reader::new` accepts any `Read`; wrapping the source in a `BufReader` is no longer needed.

## [0.3.4] - 2026-05-11

### Fixed

- Syntax errors inside multi-line quoted fields report the line they are on, not the line the record started on.

## [0.3.3] - 2026-04-02

### Added

- `Record::iter` and `Record::into_fields`.
