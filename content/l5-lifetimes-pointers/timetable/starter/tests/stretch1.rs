use l5_timetable::parse_departure;

#[test]
fn stops_lists_the_calling_points_then_the_destination() {
    let departure =
        parse_departure("07:42 | Château-Lérin | 4 | Saltmarsh, Bérigny ,Upper Wendle").unwrap();
    assert_eq!(
        departure.stops(),
        ["Saltmarsh", "Bérigny", "Upper Wendle", "Château-Lérin"]
    );
}

#[test]
fn a_non_stop_train_stops_only_at_its_destination() {
    let departure = parse_departure("08:05 | Kirkby Fell | 1 |").unwrap();
    assert_eq!(departure.stops(), ["Kirkby Fell"]);
    assert_eq!(departure.next_stop(), "Kirkby Fell");
}

#[test]
fn next_stop_is_the_first_calling_point() {
    let departure =
        parse_departure("07:15 | Millbrook Parkway | 2 | Ashby Road, Coldwater").unwrap();
    assert_eq!(departure.next_stop(), "Ashby Road");
}

#[test]
fn calls_at_matches_whole_station_names_on_the_way_or_at_the_end() {
    let departure =
        parse_departure("07:15 | Millbrook Parkway | 2 | Ashby Road, Coldwater").unwrap();
    assert!(departure.calls_at("Coldwater"));
    assert!(departure.calls_at("Millbrook Parkway"));
    assert!(!departure.calls_at("Ashby"));
    assert!(!departure.calls_at("Ashcombe Central"));
}

#[test]
fn a_station_name_can_be_kept_after_the_departure_is_gone() {
    let line = String::from("07:42 | Château-Lérin | 4 | Saltmarsh, Bérigny");
    let next: &str = {
        let departure = parse_departure(&line).unwrap();
        departure.next_stop()
    };
    assert_eq!(next, "Saltmarsh");
}

#[test]
fn the_stops_can_be_kept_after_the_departure_is_gone() {
    let line = String::from("07:15 | Millbrook Parkway | 2 | Ashby Road, Coldwater");
    let stops: Vec<&str> = {
        let departure = parse_departure(&line).unwrap();
        departure.stops()
    };
    assert_eq!(stops, ["Ashby Road", "Coldwater", "Millbrook Parkway"]);
}
