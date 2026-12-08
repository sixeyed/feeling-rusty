use l5_timetable::{parse_departure, parse_timetable, Departure};

const BOARD: &str = "Ashcombe Central
07:15 | Millbrook Parkway | 2 | Ashby Road, Coldwater
07:42 | Château-Lérin | 4 | Saltmarsh, Bérigny, Upper Wendle

08:05 | Kirkby Fell | 1 |
08:30 | Coldwater | 3 | Ashby Road
";

/// True if `part` sits inside `text` in memory: its first byte is at or
/// after `text`'s first byte, and its last byte at or before `text`'s last.
/// A copy, even one with the same characters, is somewhere else.
fn lies_inside(part: &str, text: &str) -> bool {
    let text_start = text.as_ptr() as usize;
    let part_start = part.as_ptr() as usize;
    part_start >= text_start && part_start + part.len() <= text_start + text.len()
}

#[test]
fn the_first_line_names_the_station() {
    let timetable = parse_timetable(BOARD).unwrap();
    assert_eq!(timetable.station, "Ashcombe Central");
}

#[test]
fn every_other_line_is_a_departure_in_order_and_blank_lines_are_skipped() {
    let timetable = parse_timetable(BOARD).unwrap();
    let times: Vec<&str> = timetable.departures.iter().map(|d| d.time).collect();
    assert_eq!(times, ["07:15", "07:42", "08:05", "08:30"]);
    assert_eq!(
        timetable.departures[1],
        parse_departure("07:42 | Château-Lérin | 4 | Saltmarsh, Bérigny, Upper Wendle").unwrap()
    );
}

#[test]
fn a_station_with_no_trains_has_an_empty_timetable() {
    let timetable = parse_timetable("Upper Wendle\n").unwrap();
    assert_eq!(timetable.station, "Upper Wendle");
    assert!(timetable.departures.is_empty());
}

#[test]
fn a_bad_line_or_a_missing_station_spoils_the_whole_timetable() {
    assert_eq!(
        parse_timetable("Ashcombe Central\n07:15 | Coldwater | 3\n"),
        None
    );
    assert_eq!(
        parse_timetable("\n07:15 | Coldwater | 3 | Ashby Road\n"),
        None
    );
    assert_eq!(parse_timetable(""), None);
}

#[test]
fn nothing_is_copied_out_of_the_text() {
    let text = String::from(BOARD);
    let timetable = parse_timetable(&text).unwrap();
    assert!(lies_inside(timetable.station, &text));
    for departure in &timetable.departures {
        assert!(lies_inside(departure.time, &text));
        assert!(lies_inside(departure.destination, &text));
        assert!(lies_inside(departure.platform, &text));
        assert!(lies_inside(departure.calling_points, &text));
    }
    // The check itself: a copy with the same characters isn't inside.
    assert!(!lies_inside(&String::from("Ashcombe Central"), &text));
}

#[test]
fn trains_to_finds_every_train_that_stops_at_a_station() {
    let timetable = parse_timetable(BOARD).unwrap();
    // References into the timetable, not copies of its departures.
    let found: Vec<&Departure> = timetable.trains_to("Coldwater");
    let times: Vec<&str> = found.iter().map(|d| d.time).collect();
    assert_eq!(times, ["07:15", "08:30"]);
    assert!(timetable.trains_to("Ashcombe Central").is_empty());
}

#[test]
fn a_departure_can_be_kept_after_the_timetable_is_gone() {
    let text = String::from(BOARD);
    let last = {
        let timetable = parse_timetable(&text).unwrap();
        timetable.departures.into_iter().last().unwrap()
    };
    assert_eq!(last.destination, "Coldwater");
    assert!(lies_inside(last.destination, &text));
}
