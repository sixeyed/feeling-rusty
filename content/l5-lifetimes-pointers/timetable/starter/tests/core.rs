use l5_timetable::parse_departure;

#[test]
fn reads_the_four_fields_of_a_departure() {
    let departure = parse_departure("07:15|Millbrook Parkway|2|Ashby Road, Coldwater").unwrap();
    assert_eq!(departure.time, "07:15");
    assert_eq!(departure.destination, "Millbrook Parkway");
    assert_eq!(departure.platform, "2");
    assert_eq!(departure.calling_points, "Ashby Road, Coldwater");
}

#[test]
fn trims_the_spaces_around_each_field() {
    let departure = parse_departure("  08:30 | Coldwater |  3b | Ashby Road  ").unwrap();
    assert_eq!(departure.time, "08:30");
    assert_eq!(departure.destination, "Coldwater");
    assert_eq!(departure.platform, "3b");
    assert_eq!(departure.calling_points, "Ashby Road");
}

#[test]
fn keeps_accented_station_names_whole() {
    let line = String::from("07:42 | Château-Lérin | 4 | Saltmarsh, Bérigny");
    let departure = parse_departure(&line).unwrap();
    assert_eq!(departure.destination, "Château-Lérin");
    assert_eq!(departure.calling_points, "Saltmarsh, Bérigny");
}

#[test]
fn a_non_stop_train_has_no_calling_points() {
    let departure = parse_departure("08:05 | Kirkby Fell | 1 |").unwrap();
    assert_eq!(departure.destination, "Kirkby Fell");
    assert_eq!(departure.calling_points, "");
}

#[test]
fn rejects_a_line_without_exactly_four_fields() {
    assert_eq!(parse_departure("07:15 | Millbrook Parkway | 2"), None);
    assert_eq!(
        parse_departure("07:15 | Millbrook Parkway | 2 | Ashby Road | 9"),
        None
    );
    assert_eq!(parse_departure("Ashcombe Central"), None);
    assert_eq!(parse_departure(""), None);
}

#[test]
fn rejects_a_missing_time_destination_or_platform() {
    assert_eq!(
        parse_departure(" | Millbrook Parkway | 2 | Ashby Road"),
        None
    );
    assert_eq!(parse_departure("07:15 |  | 2 | Ashby Road"), None);
    assert_eq!(
        parse_departure("07:15 | Millbrook Parkway |   | Ashby Road"),
        None
    );
}
