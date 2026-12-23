//! The running total for the bill, kept for the whole program, and the price
//! list it's charged at. Every function here is safe to call from any thread.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

/// The litres recorded since the program started.
static TOTAL_LITRES: AtomicU64 = AtomicU64::new(0);

/// The price list, loaded the first time it's needed.
static TARIFF: OnceLock<Tariff> = OnceLock::new();

/// The price list as the water company sends it.
const PRICE_LIST: &str = "pence per cubic metre: 213\nstanding charge in pence: 31";

/// What the water costs.
#[derive(Debug, PartialEq, Eq)]
pub struct Tariff {
    /// Pence for each cubic metre, which is 1000 litres.
    pub pence_per_cubic_metre: u64,
    /// Pence a day, however much water is used.
    pub standing_charge_pence: u64,
}

impl Tariff {
    /// Reads the price list.
    fn load() -> Tariff {
        let price = |name: &str| {
            PRICE_LIST
                .lines()
                .find_map(|line| line.strip_prefix(name)?.strip_prefix(": "))
                .and_then(|pence| pence.parse().ok())
                .expect("the price list has every price")
        };
        Tariff {
            pence_per_cubic_metre: price("pence per cubic metre"),
            standing_charge_pence: price("standing charge in pence"),
        }
    }
}

/// Adds `litres` to the running total.
pub fn record(litres: u64) {
    // Relaxed is enough: each addition is one indivisible step, and no other
    // memory is published along with the count.
    TOTAL_LITRES.fetch_add(litres, Ordering::Relaxed);
}

/// The litres recorded so far.
pub fn total() -> u64 {
    TOTAL_LITRES.load(Ordering::Relaxed)
}

/// The price list, loaded on the first call. Every caller, on any thread,
/// gets the same one.
pub fn tariff() -> &'static Tariff {
    TARIFF.get_or_init(Tariff::load)
}
