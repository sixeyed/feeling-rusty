use l2_trail_profile::{first_waypoint, short_name, waypoint};

fn line() -> String {
    String::from("Trailhead,Birch Hollow,Col de l'Épine,Summit")
}

#[test]
fn first_waypoint_splits_the_line_into_two_views_at_the_first_comma() {
    let line = line();
    let (name, rest) = first_waypoint(&line);
    assert_eq!(name, "Trailhead");
    assert_eq!(rest, "Birch Hollow,Col de l'Épine,Summit");
    assert_eq!(name.as_ptr(), line.as_ptr());
    assert_eq!(rest.as_ptr(), line["Trailhead,".len()..].as_ptr());
}

#[test]
fn first_waypoint_of_a_line_with_no_comma_is_the_whole_line() {
    assert_eq!(first_waypoint("Summit"), ("Summit", ""));
    assert_eq!(first_waypoint(""), ("", ""));
}

#[test]
fn waypoint_finds_a_name_by_position() {
    let line = line();
    assert_eq!(waypoint(&line, 0), "Trailhead");
    assert_eq!(waypoint(&line, 1), "Birch Hollow");
    assert_eq!(waypoint(&line, 1).as_ptr(), line[10..].as_ptr());
}

#[test]
fn waypoint_past_the_last_name_is_empty() {
    let line = line();
    assert_eq!(waypoint(&line, 4), "");
    assert_eq!(waypoint(&line, 40), "");
    assert_eq!(waypoint("Ford,,Ridge", 1), "");
    assert_eq!(waypoint("Ford,,Ridge", 2), "Ridge");
}

#[test]
fn short_name_cuts_long_names_and_keeps_short_ones() {
    assert_eq!(short_name("Birch Hollow", 5), "Birch");
    assert_eq!(short_name("Summit", 6), "Summit");
    assert_eq!(short_name("Summit", 10), "Summit");
    assert_eq!(short_name("Summit", 0), "");
}

#[test]
fn short_name_counts_characters_not_bytes() {
    assert_eq!(short_name("Col de l'Épine", 10), "Col de l'É");
    assert_eq!(short_name("Épine", 1), "É");
    assert_eq!(short_name("Épine", 5), "Épine");
}

#[test]
fn accented_waypoints_come_out_whole_and_still_point_into_the_line() {
    let line = line();
    assert_eq!(waypoint(&line, 2), "Col de l'Épine");
    assert_eq!(waypoint(&line, 3), "Summit");
    let short = short_name(waypoint(&line, 2), 3);
    assert_eq!(short, "Col");
    assert_eq!(short.as_ptr(), line[23..].as_ptr());
}
