use std::fs;
use std::path::Path;

use l10_seating_plan::{Plan, Seat, SeatRow};

/// A row of `N` seats with the seats whose numbers are in `sold` booked.
fn row<const N: usize>(sold: &[usize]) -> [Seat; N] {
    let mut seats = Plan::<1, N>::new().grid()[0];
    for &number in sold {
        seats[number - 1].booked = true;
    }
    seats
}

/// Only builds if `R` itself implements `SeatRow`, not just something it
/// turns into, such as a slice.
fn free_in<R: SeatRow>(row: &R) -> usize {
    row.free_seats()
}

#[test]
fn rows_are_twelve_seats_unless_you_say_otherwise() {
    let plan: Plan<8> = Plan::new();
    let grid: &[[Seat; 12]; 8] = plan.grid();
    assert_eq!(grid[7][11].number, 12);
    assert_eq!(Plan::<8>::capacity(), 96);
}

#[test]
fn a_row_of_any_length_counts_its_free_seats() {
    assert_eq!(free_in(&row::<3>(&[2])), 2);
    assert_eq!(free_in(&row::<12>(&[1, 12])), 10);
    assert_eq!(free_in(&row::<40>(&[])), 40);
    let plan: Plan<2, 5> = Plan::new();
    assert_eq!(plan.grid()[1].free_seats(), 5);
}

#[test]
fn find_block_gives_the_first_seat_of_the_leftmost_free_run() {
    let seats: [Seat; 8] = row(&[1, 4]);
    assert_eq!(seats.find_block::<1>(), Some(2));
    assert_eq!(seats.find_block::<2>(), Some(2));
    assert_eq!(seats.find_block::<3>(), Some(5));
    assert_eq!(seats.find_block::<4>(), Some(5));
    assert_eq!(seats.find_block::<5>(), None);
}

#[test]
fn find_block_finds_a_run_that_ends_the_row_or_fills_it() {
    let seats: [Seat; 6] = row(&[1, 2, 3]);
    assert_eq!(seats.find_block::<3>(), Some(4));
    let empty: [Seat; 6] = row(&[]);
    assert_eq!(empty.find_block::<6>(), Some(1));
    let gappy: [Seat; 6] = row(&[2, 4, 6]);
    assert_eq!(gappy.find_block::<2>(), None);
    let full: [Seat; 6] = row(&[1, 2, 3, 4, 5, 6]);
    assert_eq!(full.find_block::<1>(), None);
}

/// Every `.rs` file under `src/`, with `//` comments removed and with no
/// whitespace at all, so any spacing matches.
fn source_without_comments_or_spaces() -> String {
    fn walk(dir: &Path, out: &mut String) {
        for entry in fs::read_dir(dir).expect("read src/") {
            let path = entry.expect("read an entry in src/").path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                for line in fs::read_to_string(&path)
                    .expect("read a source file")
                    .lines()
                {
                    let code = line.split("//").next().unwrap_or("");
                    out.extend(code.chars().filter(|c| !c.is_whitespace()));
                }
            }
        }
    }
    let mut out = String::new();
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut out);
    out
}

#[test]
fn find_block_checks_the_size_of_the_block_at_compile_time() {
    let source = source_without_comments_or_spaces();
    assert!(
        source.contains("const{assert!("),
        "no `const {{ assert!(..) }}` block found in src/: find_block's check that K fits \
         in the row should happen when the code compiles, not when it runs"
    );
}
