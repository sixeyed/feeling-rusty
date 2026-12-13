//! The sorting belt at Wharfedale parcel depot. Parcels come off the vans
//! from the hub, and the sorter sends each one to the bay for its postcode
//! area, or to the heavy bay if it takes two people to lift. A parcel it
//! can't place is set aside for someone to deal with by hand, and the log
//! says which one and why.

pub mod stretch3;

use log::{log_enabled, Level};
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use tracing::{debug, info, warn};

/// The bay for parcels that take two people to lift, whatever their area.
pub const HEAVY_BAY: &str = "HV";

/// The heaviest parcel one person may lift, in grams.
const ONE_PERSON_LIMIT: u32 = 20_000;
/// The lightest parcel that takes two people.
const TWO_PERSON_FROM: u32 = ONE_PERSON_LIMIT + 1;
/// The heaviest parcel the depot takes at all.
const DEPOT_LIMIT: u32 = 30_000;

/// One parcel off the belt.
#[derive(Debug, Clone, PartialEq)]
pub struct Parcel {
    pub id: String,
    pub postcode: String,
    pub weight_grams: u32,
    /// The customer's address, for the driver. Nobody else needs it.
    pub address: String,
}

impl Parcel {
    pub fn new(id: &str, postcode: &str, weight_grams: u32, address: &str) -> Parcel {
        Parcel {
            id: id.to_string(),
            postcode: postcode.to_string(),
            weight_grams,
            address: address.to_string(),
        }
    }
}

/// How many people it takes to lift a parcel.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Handling {
    OnePerson,
    TwoPerson,
}

/// Why a parcel can't go in a bay.
#[derive(Debug, Clone, PartialEq)]
enum SetAside {
    Unreadable,
    NoRoute { area: String },
    NotWeighed,
    TooHeavy { grams: u32 },
}

impl fmt::Display for SetAside {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SetAside::Unreadable => write!(f, "no postcode area on the label"),
            SetAside::NoRoute { area } => write!(f, "no route for postcode area {area}"),
            SetAside::NotWeighed => write!(f, "it was never weighed"),
            SetAside::TooHeavy { grams } => {
                write!(f, "{grams} g is over the depot's limit of {DEPOT_LIMIT} g")
            }
        }
    }
}

/// The sorter: which bay serves which postcode area, and how many parcels
/// each bay has had since the sorter started.
pub struct Sorter {
    routes: HashMap<String, String>,
    loads: BTreeMap<String, usize>,
    reports_built: Cell<usize>,
}

impl Sorter {
    /// A sorter with `routes`, each a postcode area and the bay that serves it.
    pub fn new(routes: &[(&str, &str)]) -> Sorter {
        let routes: HashMap<String, String> = routes
            .iter()
            .map(|(area, bay)| (area.to_string(), bay.to_string()))
            .collect();
        info!("sorter ready with {} routes", routes.len());
        Sorter {
            routes,
            loads: BTreeMap::new(),
            reports_built: Cell::new(0),
        }
    }

    /// Sorts a batch of parcels into bays, and returns each bay's parcel ids
    /// in the order they came off the belt. Parcels that can't go in a bay
    /// are set aside, and the log says why.
    pub fn sort(&mut self, parcels: &[Parcel]) -> BTreeMap<String, Vec<String>> {
        let mut bays: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut set_aside = 0;
        for parcel in parcels {
            match self.place(parcel) {
                Some(bay) => bays.entry(bay).or_default().push(parcel.id.clone()),
                None => set_aside += 1,
            }
        }
        info!(
            "sorted {} parcels: {} in bays, {} set aside",
            parcels.len(),
            parcels.len() - set_aside,
            set_aside
        );
        if log_enabled!(Level::Debug) {
            debug!("loads: {}", self.load_report());
        }
        bays
    }

    /// Decides one parcel's bay and counts it in, or says why it's set aside.
    #[tracing::instrument(
        name = "parcel",
        level = "debug",
        skip_all,
        fields(id = %parcel.id, bay = tracing::field::Empty)
    )]
    fn place(&mut self, parcel: &Parcel) -> Option<String> {
        match self.bay_for(parcel) {
            Ok(bay) => {
                tracing::Span::current().record("bay", bay.as_str());
                debug!("{} goes to bay {bay}", parcel.id);
                *self.loads.entry(bay.clone()).or_default() += 1;
                Some(bay)
            }
            Err(reason) => {
                warn!("{} set aside: {reason}", parcel.id);
                None
            }
        }
    }

    /// The bay a parcel belongs in.
    fn bay_for(&self, parcel: &Parcel) -> Result<String, SetAside> {
        let area = area_of(&parcel.postcode).ok_or(SetAside::Unreadable)?;
        let Some(area_bay) = self.routes.get(&area) else {
            return Err(SetAside::NoRoute { area });
        };
        let handling = handling(parcel.weight_grams)?;
        debug!(
            "{} is for area {area}, bay {area_bay}, {handling:?}",
            parcel.id
        );
        Ok(match handling {
            Handling::OnePerson => area_bay.clone(),
            Handling::TwoPerson => HEAVY_BAY.to_string(),
        })
    }

    /// One entry for each bay that's had a parcel since the sorter started,
    /// in bay order: `A3 12, C1 4, HV 1`. On a busy day it walks hundreds of
    /// bays, so the sorter counts how many times it's been built.
    pub fn load_report(&self) -> String {
        self.reports_built.set(self.reports_built.get() + 1);
        let entries: Vec<String> = self
            .loads
            .iter()
            .map(|(bay, count)| format!("{bay} {count}"))
            .collect();
        entries.join(", ")
    }

    /// How many times `load_report` has been called.
    pub fn reports_built(&self) -> usize {
        self.reports_built.get()
    }
}

/// The postcode's area: the letters it starts with, in capitals, so
/// `"ls6 1aa"` is in `LS`. `None` if it doesn't start with a letter.
fn area_of(postcode: &str) -> Option<String> {
    let area: String = postcode
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if area.is_empty() {
        None
    } else {
        Some(area)
    }
}

/// How a parcel of this weight is handled, if the depot takes it at all.
fn handling(weight_grams: u32) -> Result<Handling, SetAside> {
    match weight_grams {
        0 => Err(SetAside::NotWeighed),
        grams if grams <= ONE_PERSON_LIMIT => Ok(Handling::OnePerson),
        TWO_PERSON_FROM..=DEPOT_LIMIT => Ok(Handling::TwoPerson),
        grams => Err(SetAside::TooHeavy { grams }),
    }
}
