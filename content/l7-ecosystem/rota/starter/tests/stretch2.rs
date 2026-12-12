use chrono::NaiveDate;
use l7_rota::{shuffled_week, Shift};
use rand::rngs::{SmallRng, StdRng};
use rand::SeedableRng;
use std::collections::HashMap;

const STAFF: [&str; 3] = ["Asha", "Ben", "Cara"];
const FOUR: [&str; 4] = ["Asha", "Ben", "Cara", "Dev"];

fn monday() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 14).expect("a real date")
}

/// The rota `shuffled_week` makes for `staff` with a generator seeded with `seed`.
fn rota(seed: u64, staff: &[&str]) -> Vec<Shift> {
    let mut rng = StdRng::seed_from_u64(seed);
    shuffled_week(monday(), staff, &mut rng)
}

#[test]
fn every_seed_gives_the_same_seven_days() {
    let days: Vec<NaiveDate> = monday().iter_days().take(7).collect();
    for seed in 0..50 {
        let dates: Vec<NaiveDate> = rota(seed, &STAFF).iter().map(|s| s.date).collect();
        assert_eq!(dates, days, "seed {seed}");
    }
}

#[test]
fn every_seed_shares_the_week_out_fairly() {
    for staff in [&STAFF[..], &FOUR[..]] {
        for seed in 0..50 {
            let shifts = rota(seed, staff);
            let mut counts: HashMap<&str, usize> = HashMap::new();
            for shift in &shifts {
                *counts.entry(shift.person.as_str()).or_default() += 1;
            }
            let fewest = 7 / staff.len();
            for person in staff {
                let count = counts.remove(person).unwrap_or(0);
                assert!(
                    count == fewest || count == fewest + 1,
                    "seed {seed}: {person} has {count} shifts out of 7 among {} people",
                    staff.len()
                );
            }
            assert!(
                counts.is_empty(),
                "seed {seed}: {counts:?} aren't on the staff"
            );
        }
    }
}

#[test]
fn nobody_works_two_days_running() {
    for seed in 0..50 {
        let shifts = rota(seed, &STAFF);
        for pair in shifts.windows(2) {
            assert_ne!(
                pair[0].person, pair[1].person,
                "seed {seed}: {} works {} and {}",
                pair[0].person, pair[0].date, pair[1].date
            );
        }
    }
}

#[test]
fn the_same_seed_gives_the_same_rota() {
    for seed in 0..10 {
        assert_eq!(rota(seed, &STAFF), rota(seed, &STAFF), "seed {seed}");
    }
}

#[test]
fn different_seeds_give_different_rotas() {
    let first = rota(0, &STAFF);
    assert!(
        (1..20).any(|seed| rota(seed, &STAFF) != first),
        "twenty seeds all gave the same rota: is the staff being shuffled?"
    );
}

#[test]
fn any_generator_will_do() {
    for seed in 0..10 {
        let mut first = SmallRng::seed_from_u64(seed);
        let mut second = SmallRng::seed_from_u64(seed);
        let rota = shuffled_week(monday(), &STAFF, &mut first);
        assert_eq!(rota.len(), 7, "seed {seed}");
        assert_eq!(
            rota,
            shuffled_week(monday(), &STAFF, &mut second),
            "seed {seed}"
        );
    }
}
