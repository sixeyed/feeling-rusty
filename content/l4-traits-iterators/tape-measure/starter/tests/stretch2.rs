use l4_tape_measure::{saw_settings, Length};
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

/// A length exactly as written on the cut list, with no carrying.
fn ft_in(feet: u32, inches: u32) -> Length {
    Length { feet, inches }
}

/// The hash of `length` from a hasher that starts the same way every time.
fn hash_of(length: Length) -> u64 {
    let mut hasher = DefaultHasher::new();
    length.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn equal_lengths_have_equal_hashes() {
    assert_eq!(hash_of(ft_in(1, 12)), hash_of(ft_in(2, 0)));
    assert_eq!(hash_of(ft_in(0, 30)), hash_of(ft_in(2, 6)));
}

#[test]
fn different_lengths_have_different_hashes() {
    let two_feet = hash_of(ft_in(2, 0));
    assert_ne!(two_feet, hash_of(ft_in(2, 1)));
    assert_ne!(two_feet, hash_of(ft_in(3, 0)));
    assert_ne!(two_feet, hash_of(ft_in(0, 2)));
}

#[test]
fn a_set_holds_a_length_once_however_it_was_written() {
    let mut lengths = HashSet::new();
    assert!(lengths.insert(ft_in(2, 0)));
    assert!(!lengths.insert(ft_in(1, 12)));
    assert!(!lengths.insert(ft_in(0, 24)));
    assert_eq!(lengths.len(), 1);
}

#[test]
fn a_set_finds_a_length_however_it_is_asked_for() {
    let mut lengths = HashSet::new();
    for feet in 1..=20 {
        lengths.insert(ft_in(feet, 0));
    }
    for feet in 1..=20 {
        assert!(lengths.contains(&ft_in(feet - 1, 12)));
    }
}

#[test]
fn saw_settings_counts_each_length_once() {
    let mut cuts = Vec::new();
    for feet in 1..=20 {
        cuts.push(ft_in(feet, 0));
        cuts.push(ft_in(feet - 1, 12));
    }
    assert_eq!(saw_settings(&cuts), 20);
}
