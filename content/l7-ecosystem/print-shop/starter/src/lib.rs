//! Quotes for a print shop: business cards, flyers and posters.
//!
//! The shop's website sends an order with one job on each line, and
//! [`quote_order`] sends back the quote to show the customer.

use std::fmt;

/// Something the shop prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Product {
    BusinessCards,
    Flyers,
    Posters,
}

impl Product {
    /// The product's name, as a quote shows it.
    pub fn name(self) -> &'static str {
        match self {
            Product::BusinessCards => "Business cards",
            Product::Flyers => "Flyers",
            Product::Posters => "Posters",
        }
    }
}

/// Quotes a whole order, one job on each line, and returns the text to show
/// the customer: a line for each job, then delivery and the total. Blank
/// lines are skipped.
pub fn quote_order(order: &str) -> Result<String, OrderError> {
    let mut basket = Basket::new();
    for line in order.lines().filter(|line| !line.trim().is_empty()) {
        basket.add_line(line)?;
    }
    if basket.is_empty() {
        return Err(OrderError::EmptyOrder);
    }
    Ok(basket.summary())
}

// ----------------------------------------------------------------------------
// Pricing: what a job costs
// ----------------------------------------------------------------------------

/// A quote for one job. Every amount is in pence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quote {
    pub product: Product,
    pub copies: u32,
    pub setup_pence: u32,
    pub printing_pence: u32,
    pub discount_pence: u32,
    pub total_pence: u32,
}

/// Quotes `copies` of `product`: a setup charge for the job, a price for
/// each copy, and a discount off the printing for long runs.
pub fn quote(product: Product, copies: u32) -> Quote {
    let setup_pence = setup_pence(product);
    let printing_pence = unit_pence(product) * copies;
    let discount_pence = printing_pence * discount_percent(copies) / 100;
    Quote {
        product,
        copies,
        setup_pence,
        printing_pence,
        discount_pence,
        total_pence: setup_pence + printing_pence - discount_pence,
    }
}

/// The charge for setting up the press, once per job.
fn setup_pence(product: Product) -> u32 {
    match product {
        Product::BusinessCards => 800,
        Product::Flyers => 1200,
        Product::Posters => 500,
    }
}

/// The price of one copy.
fn unit_pence(product: Product) -> u32 {
    match product {
        Product::BusinessCards => 4,
        Product::Flyers => 9,
        Product::Posters => 150,
    }
}

/// The discount off the printing: 10% from 500 copies, 15% from 1000.
fn discount_percent(copies: u32) -> u32 {
    match copies {
        0..=499 => 0,
        500..=999 => 10,
        _ => 15,
    }
}

impl fmt::Display for Quote {
    /// `Flyers x 250: £34.50`, with `(saved £4.50)` after it if there's a
    /// discount.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} x {}: {}",
            self.product.name(),
            self.copies,
            format_pence(self.total_pence)
        )?;
        if self.discount_pence > 0 {
            write!(f, " (saved {})", format_pence(self.discount_pence))?;
        }
        Ok(())
    }
}

/// Writes an amount in pence as pounds, such as `£34.50`.
fn format_pence(pence: u32) -> String {
    format!("£{}.{:02}", pence / 100, pence % 100)
}

// ----------------------------------------------------------------------------
// Order errors: why an order couldn't be quoted
// ----------------------------------------------------------------------------

/// The most copies the press can run in one job.
const MAX_COPIES: u32 = 5000;

/// Why an order couldn't be quoted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderError {
    /// The order has no jobs in it.
    EmptyOrder,
    /// A line has no product after its number of copies.
    MissingProduct,
    /// A line doesn't start with a number of copies.
    BadCount(String),
    /// A line asks for something the shop doesn't print.
    UnknownProduct(String),
    /// A job asks for no copies.
    NoCopies,
    /// A job asks for more copies than the press can run.
    TooMany(u32),
}

impl fmt::Display for OrderError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            OrderError::EmptyOrder => write!(f, "the order has no jobs in it"),
            OrderError::MissingProduct => {
                write!(f, "every line needs a number of copies and a product")
            }
            OrderError::BadCount(count) => write!(f, "\"{count}\" isn't a number of copies"),
            OrderError::UnknownProduct(name) => write!(f, "the shop doesn't print {name}"),
            OrderError::NoCopies => write!(f, "a job needs at least one copy"),
            OrderError::TooMany(copies) => write!(
                f,
                "the press can't run {copies} copies: the most is {MAX_COPIES}"
            ),
        }
    }
}

impl std::error::Error for OrderError {}

// ----------------------------------------------------------------------------
// Order lines: reading one line of an order, such as `250 flyers`
// ----------------------------------------------------------------------------

/// One job: a number of copies of one product, from 1 to 5000.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Job {
    pub product: Product,
    pub copies: u32,
}

/// Reads a line such as `250 flyers`: a number of copies, then a product,
/// in any case, singular or plural.
pub fn parse_line(line: &str) -> Result<Job, OrderError> {
    let mut words = line.split_whitespace();
    let count = words.next().ok_or(OrderError::MissingProduct)?;
    let copies = count
        .parse()
        .map_err(|_| OrderError::BadCount(count.to_string()))?;
    let name = words.collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(OrderError::MissingProduct);
    }
    let product = match parse_product(&name) {
        Some(product) => product,
        None => return Err(OrderError::UnknownProduct(name)),
    };
    if copies == 0 {
        return Err(OrderError::NoCopies);
    }
    if copies > MAX_COPIES {
        return Err(OrderError::TooMany(copies));
    }
    Ok(Job { product, copies })
}

/// The product a customer means by `name`, if the shop prints it.
fn parse_product(name: &str) -> Option<Product> {
    match name.to_lowercase().as_str() {
        "business card" | "business cards" => Some(Product::BusinessCards),
        "flyer" | "flyers" => Some(Product::Flyers),
        "poster" | "posters" => Some(Product::Posters),
        _ => None,
    }
}

// ----------------------------------------------------------------------------
// Baskets: the jobs in one order, and what they all cost
// ----------------------------------------------------------------------------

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
            .map(|job| quote(job.product, job.copies))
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
