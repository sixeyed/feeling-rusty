//! A basket of jobs, and what the whole order costs.

use super::line::{parse_line, Job};
use super::OrderError;
use crate::pricing::{format_pence, quote, Quote};

/// Delivery for an order under the free-delivery limit.
const DELIVERY_PENCE: u32 = 495;
/// Orders whose jobs come to this much or more are delivered free.
const FREE_DELIVERY_FROM_PENCE: u32 = 5000;

/// The jobs in one order.
#[derive(Debug, Default)]
pub struct Basket {
    jobs: Vec<Job>,
}

impl Basket {
    /// An empty basket.
    pub fn new() -> Basket {
        Basket::default()
    }

    /// Adds a job to the basket.
    pub fn add(&mut self, job: Job) {
        self.jobs.push(job);
    }

    /// Reads a line such as `250 flyers` and adds its job. A line that
    /// can't be read adds nothing.
    pub fn add_line(&mut self, line: &str) -> Result<(), OrderError> {
        self.add(parse_line(line)?);
        Ok(())
    }

    /// Whether the basket has no jobs in it.
    pub fn is_empty(&self) -> bool {
        self.jobs.is_empty()
    }

    /// A quote for each job, in the order they were added.
    pub fn quotes(&self) -> Vec<Quote> {
        self.jobs
            .iter()
            .map(|job| quote(job.product(), job.copies()))
            .collect()
    }

    /// What the jobs come to, before delivery.
    fn jobs_pence(&self) -> u32 {
        self.quotes().iter().map(|quote| quote.total_pence).sum()
    }

    /// Delivery: free for an empty basket, or once the jobs come to £50.
    pub fn delivery_pence(&self) -> u32 {
        if self.is_empty() || self.jobs_pence() >= FREE_DELIVERY_FROM_PENCE {
            0
        } else {
            DELIVERY_PENCE
        }
    }

    /// The whole order: the jobs and delivery.
    pub fn total_pence(&self) -> u32 {
        self.jobs_pence() + self.delivery_pence()
    }

    /// The quote to show the customer: a line for each job, then delivery
    /// and the total.
    pub fn summary(&self) -> String {
        let mut lines: Vec<String> = self.quotes().iter().map(Quote::to_string).collect();
        lines.push(match self.delivery_pence() {
            0 => String::from("Delivery: free"),
            pence => format!("Delivery: {}", format_pence(pence)),
        });
        lines.push(format!("Total: {}", format_pence(self.total_pence())));
        lines.join("\n")
    }
}
