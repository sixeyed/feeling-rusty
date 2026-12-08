mod common;

use std::sync::Mutex;

use common::within_two_seconds;
use l6_canal_lock::stretch3::{convoy, Event};

/// Sends `boats` off as a convoy and returns its log. Gives up after two
/// seconds.
fn send_off(boats: &'static [&'static str]) -> Vec<Event> {
    within_two_seconds(
        "the convoy to set off",
        "is a boat waiting for boats that will never come?",
        move || {
            let log = Mutex::new(Vec::new());
            convoy(boats, &log);
            log.into_inner().unwrap()
        },
    )
}

fn boats_that(log: &[Event], happened: fn(&Event) -> Option<&String>) -> Vec<String> {
    let mut boats: Vec<String> = log.iter().filter_map(happened).cloned().collect();
    boats.sort();
    boats
}

fn ready(event: &Event) -> Option<&String> {
    match event {
        Event::Ready(boat) => Some(boat),
        _ => None,
    }
}

fn horn(event: &Event) -> Option<&String> {
    match event {
        Event::Horn(boat) => Some(boat),
        _ => None,
    }
}

fn set_off(event: &Event) -> Option<&String> {
    match event {
        Event::SetOff(boat) => Some(boat),
        _ => None,
    }
}

/// Where in the log the last boat said it was ready.
fn last_ready(log: &[Event]) -> usize {
    log.iter()
        .rposition(|event| matches!(event, Event::Ready(_)))
        .expect("no boat was ready")
}

#[test]
fn no_boat_sets_off_until_every_boat_is_ready() {
    let log = send_off(&["Ada", "Bo", "Cy", "Di"]);
    let first_off = log
        .iter()
        .position(|event| matches!(event, Event::SetOff(_)))
        .expect("no boat set off");
    assert!(
        last_ready(&log) < first_off,
        "a boat set off before every boat was ready: {log:?}"
    );
}

#[test]
fn every_boat_is_ready_and_sets_off_once() {
    let log = send_off(&["Ada", "Bo", "Cy"]);
    assert_eq!(boats_that(&log, ready), ["Ada", "Bo", "Cy"]);
    assert_eq!(boats_that(&log, set_off), ["Ada", "Bo", "Cy"]);
}

#[test]
fn one_boat_sounds_its_horn_once_every_boat_is_ready() {
    let log = send_off(&["Ada", "Bo", "Cy"]);
    let horns = boats_that(&log, horn);
    assert_eq!(horns.len(), 1, "one horn should sound, not {}", horns.len());
    assert!(["Ada", "Bo", "Cy"].contains(&horns[0].as_str()));
    let sounded = log
        .iter()
        .position(|event| matches!(event, Event::Horn(_)))
        .unwrap();
    assert!(
        last_ready(&log) < sounded,
        "the horn sounded before every boat was ready: {log:?}"
    );
}

#[test]
fn a_convoy_of_one_still_sounds_its_horn() {
    let log = send_off(&["Ada"]);
    assert_eq!(
        log,
        [
            Event::Ready("Ada".to_string()),
            Event::Horn("Ada".to_string()),
            Event::SetOff("Ada".to_string()),
        ]
    );
}

#[test]
fn an_empty_convoy_logs_nothing() {
    assert!(send_off(&[]).is_empty());
}
