use l7_tide_gauge::{read_readings, Reading};
use std::io::{self, BufReader, Cursor, ErrorKind, Read};

fn reading(time: &str, metres: f64) -> Reading {
    Reading {
        time: time.to_string(),
        metres,
    }
}

/// A reader that fails every time it's read, like a gauge whose cable has
/// come loose. Chained after a `Cursor`, it gives a reader that fails
/// partway through.
struct LooseCable;

impl Read for LooseCable {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("the gauge's cable came loose"))
    }
}

#[test]
fn reads_each_reading_in_order() {
    let input = Cursor::new("06:00 3.10\n07:00 2.07\n08:00 1.18\n");
    let readings = read_readings(input).unwrap();
    assert_eq!(
        readings,
        [
            reading("06:00", 3.10),
            reading("07:00", 2.07),
            reading("08:00", 1.18)
        ]
    );
}

#[test]
fn skips_blank_lines_and_comments() {
    let input = Cursor::new(
        "# Merrow Point pier\n\n06:00 3.10\n   \n  # a gull sat on the gauge\n07:00   2.07\n",
    );
    let readings = read_readings(input).unwrap();
    assert_eq!(readings, [reading("06:00", 3.10), reading("07:00", 2.07)]);
}

#[test]
fn reads_heights_below_chart_datum_and_a_last_line_with_no_newline() {
    let input = Cursor::new("11:00 0.12\n12:00 -0.21");
    let readings = read_readings(input).unwrap();
    assert_eq!(readings, [reading("11:00", 0.12), reading("12:00", -0.21)]);
}

#[test]
fn an_empty_input_has_no_readings() {
    assert_eq!(read_readings(Cursor::new("")).unwrap(), []);
}

#[test]
fn a_bad_line_is_invalid_data_with_its_line_number_counting_every_line() {
    for (input, line) in [
        ("# Merrow Point\n\n06:00 3.10\n07:00 high\n", "line 4"),
        ("06:00\n", "line 1"),
        ("06:00 3.10\n07:00 2.07 m\n", "line 2"),
    ] {
        let error = read_readings(Cursor::new(input)).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidData, "reading {input:?}");
        let message = error.to_string();
        assert!(
            message.contains(line),
            "reading {input:?}, the error {message:?} should say {line:?}"
        );
    }
}

#[test]
fn stops_at_the_first_bad_line_without_reading_on() {
    let input = BufReader::new(Cursor::new("06:00 3.10\n07:00 high\n").chain(LooseCable));
    let error = read_readings(input).unwrap_err();
    assert_eq!(
        error.kind(),
        ErrorKind::InvalidData,
        "the bad line 2 should be the error; got {error:?}, so something read past it"
    );
    assert!(error.to_string().contains("line 2"), "got {error}");
}

#[test]
fn passes_on_an_error_from_the_reader() {
    let input = BufReader::new(Cursor::new("06:00 3.10\n07:00 2.07\n").chain(LooseCable));
    let error = read_readings(input)
        .expect_err("the reader failed, so read_readings should return its error");
    assert_eq!(error.kind(), ErrorKind::Other);
    assert_eq!(error.to_string(), "the gauge's cable came loose");
}
