//! The running total for the bill, kept for the whole program, and the price
//! list it's charged at.

/// The litres recorded since the program started.
static mut TOTAL_LITRES: u64 = 0;

/// The price list, loaded the first time it's needed.
static mut TARIFF: Option<Tariff> = None;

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
///
/// # Safety
///
/// No other thread may be calling a function in this module at the same
/// time.
pub unsafe fn record(litres: u64) {
    // SAFETY: the caller promises nothing else is reading or writing the
    // total.
    unsafe { TOTAL_LITRES += litres }
}

/// The litres recorded so far.
///
/// # Safety
///
/// No other thread may be calling a function in this module at the same
/// time.
pub unsafe fn total() -> u64 {
    // SAFETY: the caller promises nothing else is writing the total.
    unsafe { TOTAL_LITRES }
}

/// The price list, loaded on the first call.
///
/// # Safety
///
/// No other thread may be calling a function in this module at the same
/// time.
pub unsafe fn tariff() -> &'static Tariff {
    // `TARIFF.get_or_insert_with(Tariff::load)` stopped compiling in the 2024
    // edition, so this goes through a raw pointer instead.
    let tariff = &raw mut TARIFF;
    // SAFETY: the caller promises nothing else is reading or writing the
    // tariff.
    unsafe { (*tariff).get_or_insert_with(Tariff::load) }
}
