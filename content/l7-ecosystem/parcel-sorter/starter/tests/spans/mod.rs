//! Catches the spans and events the sorter makes, one test at a time.
//!
//! `capture_trace` makes a collector of its own for each call and makes it
//! the default only on the calling thread, for as long as the work runs,
//! with `tracing::subscriber::with_default`. So tests running side by side
//! never see each other's spans.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};
use tracing_core::span::Current;

/// A span the code under test made.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanSeen {
    pub name: String,
    pub level: Level,
    /// Each field's value as text: a string as it is, anything else with
    /// `{:?}`, which for a value recorded with `%` is its `Display`.
    pub fields: BTreeMap<String, String>,
    /// The span this one was made inside, as an index into `Trace::spans`.
    pub parent: Option<usize>,
}

/// An event the code under test logged.
#[derive(Debug, Clone, PartialEq)]
pub struct EventSeen {
    pub level: Level,
    /// The event's fields as text, as for `SpanSeen`; the message is the
    /// field called `message`.
    pub fields: BTreeMap<String, String>,
    /// The innermost span the event happened inside, as an index into
    /// `Trace::spans`.
    pub span: Option<usize>,
}

impl EventSeen {
    pub fn message(&self) -> &str {
        self.fields.get("message").map_or("", |message| message)
    }
}

/// Everything caught, in the order it happened.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Trace {
    pub spans: Vec<SpanSeen>,
    pub events: Vec<EventSeen>,
}

impl Trace {
    /// The spans called `name`, in the order they were made.
    pub fn spans_named(&self, name: &str) -> Vec<&SpanSeen> {
        self.spans.iter().filter(|span| span.name == name).collect()
    }

    /// The spans an event happened inside, innermost first.
    pub fn spans_around(&self, event: &EventSeen) -> Vec<&SpanSeen> {
        let mut around = Vec::new();
        let mut next = event.span;
        while let Some(index) = next {
            around.push(&self.spans[index]);
            next = self.spans[index].parent;
        }
        around
    }

    /// The events that happened inside the span at `index`, directly or in
    /// a span inside it.
    pub fn events_inside(&self, index: usize) -> Vec<&EventSeen> {
        self.events
            .iter()
            .filter(|event| {
                let mut next = event.span;
                while let Some(each) = next {
                    if each == index {
                        return true;
                    }
                    next = self.spans[each].parent;
                }
                false
            })
            .collect()
    }

    /// Every span and event, one to a line, for a failure message.
    pub fn describe(&self) -> String {
        let mut lines = Vec::new();
        for (index, span) in self.spans.iter().enumerate() {
            lines.push(format!(
                "    span #{index} {} {} {:?}, inside {:?}",
                span.level, span.name, span.fields, span.parent
            ));
        }
        for event in &self.events {
            lines.push(format!(
                "    event {} {:?}, inside span {:?}",
                event.level, event.fields, event.span
            ));
        }
        if lines.is_empty() {
            "    (nothing)".to_string()
        } else {
            lines.join("\n")
        }
    }
}

/// Runs `work` with a collector as this thread's default subscriber, and
/// returns what it returned with everything it traced.
pub fn capture_trace<T>(work: impl FnOnce() -> T) -> (T, Trace) {
    let state = Arc::new(Mutex::new(State::default()));
    let collector = Collector {
        state: Arc::clone(&state),
    };
    let result = tracing::subscriber::with_default(collector, work);
    let trace = std::mem::take(&mut state.lock().unwrap().trace);
    (result, trace)
}

#[derive(Default)]
struct State {
    trace: Trace,
    /// Each span's metadata, in the same order as `trace.spans`.
    metadata: Vec<&'static Metadata<'static>>,
    /// The spans this thread is inside, innermost last.
    entered: Vec<usize>,
}

struct Collector {
    state: Arc<Mutex<State>>,
}

/// Writes fields down as text.
struct Fields(BTreeMap<String, String>);

impl Visit for Fields {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.insert(field.name().to_string(), value.to_string());
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        self.0
            .insert(field.name().to_string(), format!("{value:?}"));
    }
}

/// Span ids start from 1; indexes into `Trace::spans` from 0.
fn index_of(id: &Id) -> usize {
    (id.into_u64() - 1) as usize
}

impl Subscriber for Collector {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, span: &Attributes<'_>) -> Id {
        let mut fields = Fields(BTreeMap::new());
        span.record(&mut fields);
        let mut state = self.state.lock().unwrap();
        let parent = match span.parent() {
            Some(parent) => Some(index_of(parent)),
            None if span.is_contextual() => state.entered.last().copied(),
            None => None,
        };
        state.trace.spans.push(SpanSeen {
            name: span.metadata().name().to_string(),
            level: *span.metadata().level(),
            fields: fields.0,
            parent,
        });
        state.metadata.push(span.metadata());
        Id::from_u64(state.trace.spans.len() as u64)
    }

    fn record(&self, span: &Id, values: &Record<'_>) {
        let mut fields = Fields(BTreeMap::new());
        values.record(&mut fields);
        let mut state = self.state.lock().unwrap();
        state.trace.spans[index_of(span)].fields.extend(fields.0);
    }

    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut fields = Fields(BTreeMap::new());
        event.record(&mut fields);
        let mut state = self.state.lock().unwrap();
        let span = match event.parent() {
            Some(parent) => Some(index_of(parent)),
            None if event.is_contextual() => state.entered.last().copied(),
            None => None,
        };
        state.trace.events.push(EventSeen {
            level: *event.metadata().level(),
            fields: fields.0,
            span,
        });
    }

    fn enter(&self, span: &Id) {
        self.state.lock().unwrap().entered.push(index_of(span));
    }

    fn current_span(&self) -> Current {
        let state = self.state.lock().unwrap();
        match state.entered.last() {
            Some(&index) => Current::new(Id::from_u64(index as u64 + 1), state.metadata[index]),
            None => Current::none(),
        }
    }

    fn exit(&self, span: &Id) {
        let mut state = self.state.lock().unwrap();
        let index = index_of(span);
        if let Some(at) = state.entered.iter().rposition(|each| *each == index) {
            state.entered.remove(at);
        }
    }
}
