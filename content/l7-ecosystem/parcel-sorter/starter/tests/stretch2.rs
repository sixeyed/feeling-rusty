mod common;
mod spans;

use common::{depot, parcel};
use spans::capture_trace;
use tracing::Level;

#[test]
fn each_parcel_gets_a_debug_span_called_parcel_with_its_id() {
    let mut sorter = depot();
    let parcels = [
        parcel("P3001", "LS6 1AA", 900),
        parcel("P3002", "ZE2 9AA", 1_000),
        parcel("P3003", "YO8 9ZZ", 26_000),
    ];
    let (_, trace) = capture_trace(|| sorter.sort(&parcels));
    let spans = trace.spans_named("parcel");
    let ids: Vec<Option<&str>> = spans
        .iter()
        .map(|span| span.fields.get("id").map(|id| id.as_str()))
        .collect();
    assert_eq!(
        ids,
        [Some("P3001"), Some("P3002"), Some("P3003")],
        "one span called parcel for each parcel, in order, with its id; the sorter traced:\n{}",
        trace.describe()
    );
    for span in spans {
        assert_eq!(
            span.level,
            Level::DEBUG,
            "a parcel's span should be at debug, like the lines about it; the sorter traced:\n{}",
            trace.describe()
        );
    }
}

#[test]
fn a_parcels_span_records_its_bay_once_it_is_known() {
    let mut sorter = depot();
    let parcels = [
        parcel("P3011", "HG1 2BB", 12_000),
        parcel("P3012", "ZE2 9AA", 1_000),
        parcel("P3013", "BD1 1AA", 21_000),
    ];
    let (_, trace) = capture_trace(|| sorter.sort(&parcels));
    let bays: Vec<Option<&str>> = trace
        .spans_named("parcel")
        .iter()
        .map(|span| span.fields.get("bay").map(|bay| bay.as_str()))
        .collect();
    assert_eq!(
        bays,
        [Some("C1"), None, Some("HV")],
        "each parcel span's bay field should be its bay, and a set-aside parcel's should be left empty; the sorter traced:\n{}",
        trace.describe()
    );
}

#[test]
fn a_set_aside_warning_happens_inside_that_parcels_span() {
    let mut sorter = depot();
    let parcels = [
        parcel("P3021", "LS6 1AA", 900),
        parcel("P3022", "LS6 1AB", 0),
        parcel("P3023", "LS6 1AC", 900),
    ];
    let (_, trace) = capture_trace(|| sorter.sort(&parcels));
    let warnings: Vec<_> = trace
        .events
        .iter()
        .filter(|event| event.level == Level::WARN)
        .collect();
    assert_eq!(
        warnings.len(),
        1,
        "the sorter traced:\n{}",
        trace.describe()
    );
    let around: Vec<Option<&str>> = trace
        .spans_around(warnings[0])
        .iter()
        .filter(|span| span.name == "parcel")
        .map(|span| span.fields.get("id").map(|id| id.as_str()))
        .collect();
    assert_eq!(
        around,
        [Some("P3022")],
        "the warning should be inside P3022's span and no other parcel's; the sorter traced:\n{}",
        trace.describe()
    );
}

#[test]
fn each_parcels_events_are_inside_its_own_span_and_no_other() {
    let mut sorter = depot();
    let parcels = [
        parcel("P3031", "LS6 1AA", 900),
        parcel("P3032", "BD1 1AA", 25_000),
        parcel("P3033", "XX1 1AA", 900),
    ];
    let (_, trace) = capture_trace(|| sorter.sort(&parcels));
    for (index, span) in trace.spans.iter().enumerate() {
        if span.name != "parcel" {
            continue;
        }
        assert!(
            !trace.events_inside(index).is_empty(),
            "every parcel's span should have at least one event in it; the sorter traced:\n{}",
            trace.describe()
        );
    }
    for event in &trace.events {
        let parcel_spans = trace
            .spans_around(event)
            .iter()
            .filter(|span| span.name == "parcel")
            .count();
        assert!(
            parcel_spans <= 1,
            "an event is inside {parcel_spans} parcel spans at once: is a span left entered after its parcel? the sorter traced:\n{}",
            trace.describe()
        );
    }
}

#[test]
fn the_batch_summary_is_outside_every_parcel_span() {
    let mut sorter = depot();
    let parcels = [
        parcel("P3041", "LS6 1AA", 900),
        parcel("P3042", "HG1 2BB", 1_100),
    ];
    let (_, trace) = capture_trace(|| sorter.sort(&parcels));
    let summary: Vec<_> = trace
        .events
        .iter()
        .filter(|event| event.level == Level::INFO)
        .collect();
    assert_eq!(
        summary.len(),
        1,
        "one info event, the batch's summary; the sorter traced:\n{}",
        trace.describe()
    );
    assert_eq!(
        summary[0].message(),
        "sorted 2 parcels: 2 in bays, 0 set aside"
    );
    assert!(
        trace
            .spans_around(summary[0])
            .iter()
            .all(|span| span.name != "parcel"),
        "the summary is about the whole batch, not one parcel; the sorter traced:\n{}",
        trace.describe()
    );
}

#[test]
fn no_span_or_event_records_a_customers_address() {
    let mut sorter = depot();
    let parcels = [
        parcel("P3051", "LS6 1AA", 900),
        parcel("P3052", "ZE2 9AA", 1_000),
        parcel("P3053", "BD3 0AB", 45_000),
    ];
    let (_, trace) = capture_trace(|| sorter.sort(&parcels));
    assert!(!trace.spans.is_empty(), "the sorter made no spans");
    let fields = trace
        .spans
        .iter()
        .map(|span| &span.fields)
        .chain(trace.events.iter().map(|event| &event.fields));
    for each in fields {
        for (name, value) in each {
            assert!(
                !value.contains("Example Street"),
                "the field {name} has a customer's address in it:\n    {value}"
            );
        }
    }
}
