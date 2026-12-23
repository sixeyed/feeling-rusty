use l10_seating_plan::{Band, Plan};

// Worked out by the compiler: each of these only builds if the function it
// calls is a `const fn`.
const VILLAGE_HALL: Plan<6, 10> = Plan::new();
const HALL_CAPACITY: usize = Plan::<6, 10>::capacity();
const HALL_FULL_HOUSE: u32 = Plan::<6, 10>::full_house();
const FRONT_PRICE: u32 = Band::Front.price();
const SECOND_ROW: Band = Plan::<6, 10>::band(2);

#[test]
fn a_plan_can_be_made_in_a_const() {
    let mut tonight = VILLAGE_HALL;
    assert_eq!(tonight.free_seats(), 60);
    assert_eq!(tonight.seat(6, 10).map(|seat| seat.number), Some(10));
    tonight.book(1, 1).unwrap();
    assert_eq!(
        VILLAGE_HALL.free_seats(),
        60,
        "each use of a const is a fresh copy"
    );
}

#[test]
fn capacity_is_known_at_compile_time() {
    assert_eq!(HALL_CAPACITY, 60);
    let takings_per_seat = [0u32; Plan::<6, 10>::capacity()];
    assert_eq!(takings_per_seat.len(), 60);
    assert_eq!(Plan::<1, 1>::capacity(), 1);
    assert_eq!(Plan::<0, 5>::capacity(), 0);
}

#[test]
fn bands_split_the_rows_into_thirds_with_the_spare_rows_in_the_middle() {
    assert_eq!(SECOND_ROW, Band::Front);
    let six: Vec<Band> = (1..=6).map(Plan::<6, 10>::band).collect();
    use Band::*;
    assert_eq!(six, [Front, Front, Middle, Middle, Back, Back]);
    let seven: Vec<Band> = (1..=7).map(Plan::<7, 10>::band).collect();
    assert_eq!(seven, [Front, Front, Middle, Middle, Middle, Back, Back]);
    let two: Vec<Band> = (1..=2).map(Plan::<2, 10>::band).collect();
    assert_eq!(
        two,
        [Middle, Middle],
        "with fewer than three rows, every row is in the middle"
    );
}

#[test]
fn each_band_has_its_price() {
    assert_eq!(FRONT_PRICE, 3200);
    assert_eq!(Band::Middle.price(), 2400);
    assert_eq!(Band::Back.price(), 1600);
}

#[test]
fn seats_in_a_band_can_size_an_array() {
    let front = [0u8; Plan::<7, 10>::seats_in_band(Band::Front)];
    let middle = [0u8; Plan::<7, 10>::seats_in_band(Band::Middle)];
    let back = [0u8; Plan::<7, 10>::seats_in_band(Band::Back)];
    assert_eq!((front.len(), middle.len(), back.len()), (20, 30, 20));
}

#[test]
fn a_full_house_takes_every_seat_at_its_band_price() {
    // Two rows of ten at each of 32, 24 and 16 pounds.
    assert_eq!(HALL_FULL_HOUSE, 144_000);
    // Seven rows: two at the front, three in the middle, two at the back.
    assert_eq!(Plan::<7, 10>::full_house(), 64_000 + 72_000 + 32_000);
    assert_eq!(Plan::<2, 3>::full_house(), 6 * 2400);
}
