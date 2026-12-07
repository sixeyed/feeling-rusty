//! An office print room: jobs queue up for the printer and come out in turn.
//!
//! A job is a document name and a page count. Each page uses one sheet of paper.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// One document sent to the printer.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Job {
    pub document: String,
    pub pages: u32,
}

impl Job {
    /// A job to print `pages` pages of `document`.
    pub fn new(document: &str, pages: u32) -> Job {
        Job {
            document: document.to_string(),
            pages,
        }
    }
}

/// The everyday queue: first in, first out.
#[derive(Debug, Default)]
pub struct PrintQueue {
    queue: VecDeque<Job>,
}

impl PrintQueue {
    /// An empty queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a job to the back of the queue.
    pub fn submit(&mut self, job: Job) {
        self.queue.push_back(job);
    }

    /// Takes the job at the front of the queue, if there is one.
    pub fn next_job(&mut self) -> Option<Job> {
        self.queue.pop_front()
    }

    /// Puts a job that jammed back at the front, so it prints next.
    pub fn jammed(&mut self, job: Job) {
        self.queue.push_front(job);
    }

    /// The jobs still waiting, front first.
    pub fn waiting(&self) -> &VecDeque<Job> {
        &self.queue
    }

    /// The total number of pages still waiting to print.
    pub fn pages_waiting(&self) -> u32 {
        let mut total = 0;
        for job in &self.queue {
            total += job.pages;
        }
        total
    }

    /// Prints jobs from the front until the queue is empty or the job at the
    /// front needs more sheets than are left in the tray. That job stays at
    /// the front. Returns the names of the documents printed, in order.
    pub fn run(&mut self, paper: u32) -> Vec<String> {
        let mut paper = paper;
        let mut printed = Vec::new();
        while let Some(job) = self.queue.pop_front() {
            if job.pages > paper {
                self.queue.push_front(job);
                break;
            }
            paper -= job.pages;
            printed.push(job.document);
        }
        printed
    }
}

/// How soon a job is needed. Later variants rank higher.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low,
    Normal,
    Urgent,
}

/// A job waiting in the print room, with what decides its place.
///
/// The derived ordering compares fields from top to bottom: priority first,
/// then arrival, and the job itself only if both of those are equal.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ranked {
    pub priority: Priority,
    /// The order the job was submitted in, counting from 0. `Reverse` makes
    /// an earlier arrival rank higher.
    pub arrival: Reverse<u64>,
    pub job: Job,
}

/// The print room: the most urgent job prints first, and jobs of equal
/// priority print in the order they arrived.
#[derive(Debug, Default)]
pub struct PrintRoom {
    jobs: BinaryHeap<Ranked>,
    arrivals: u64,
}

impl PrintRoom {
    /// An empty print room.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a job at the given priority.
    pub fn submit(&mut self, job: Job, priority: Priority) {
        self.jobs.push(Ranked {
            priority,
            arrival: Reverse(self.arrivals),
            job,
        });
        self.arrivals += 1;
    }

    /// Takes the highest-ranked job, if there is one.
    pub fn next_job(&mut self) -> Option<Job> {
        self.jobs.pop().map(|ranked| ranked.job)
    }

    /// The jobs still waiting.
    pub fn waiting(&self) -> &BinaryHeap<Ranked> {
        &self.jobs
    }
}
