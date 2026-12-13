mod common;

use common::batch;
use l7_photo_lab::{develop_all, summarise_all, total_ink, Print, Summary};

/// Four summaries, each of several prints, made without `combine`.
fn parts() -> [Summary; 4] {
    [
        Summary {
            prints: 3,
            pixels: 1200,
            darkest: 40,
            lightest: 200,
        },
        Summary {
            prints: 2,
            pixels: 300,
            darkest: 12,
            lightest: 90,
        },
        Summary {
            prints: 5,
            pixels: 2500,
            darkest: 70,
            lightest: 255,
        },
        Summary {
            prints: 2,
            pixels: 800,
            darkest: 0,
            lightest: 180,
        },
    ]
}

/// A summary worked out from the pixels, without `Summary` or rayon.
fn by_hand(prints: &[Print]) -> Summary {
    let mut summary = Summary {
        prints: prints.len(),
        pixels: 0,
        darkest: 255,
        lightest: 0,
    };
    for print in prints {
        for &pixel in &print.pixels {
            summary.pixels += 1;
            summary.darkest = summary.darkest.min(pixel);
            summary.lightest = summary.lightest.max(pixel);
        }
    }
    summary
}

#[test]
fn combine_adds_the_counts_and_keeps_the_extremes() {
    let [a, b, _, _] = parts();
    assert_eq!(
        a.combine(b),
        Summary {
            prints: 5,
            pixels: 1500,
            darkest: 12,
            lightest: 200
        }
    );
}

#[test]
fn combine_gives_the_same_answer_however_the_parts_are_grouped() {
    let [a, b, c, d] = parts();
    let left_to_right = a.combine(b).combine(c).combine(d);
    let right_to_left = a.combine(b.combine(c.combine(d)));
    let in_pairs = a.combine(b).combine(c.combine(d));
    let middle_first = a.combine(b.combine(c)).combine(d);
    let everything = Summary {
        prints: 12,
        pixels: 4800,
        darkest: 0,
        lightest: 255,
    };
    assert_eq!(left_to_right, everything, "((a + b) + c) + d");
    assert_eq!(right_to_left, everything, "a + (b + (c + d))");
    assert_eq!(in_pairs, everything, "(a + b) + (c + d)");
    assert_eq!(middle_first, everything, "(a + (b + c)) + d");
}

#[test]
fn combining_with_empty_changes_nothing_on_either_side() {
    for part in parts() {
        assert_eq!(Summary::empty().combine(part), part, "empty + {part:?}");
        assert_eq!(part.combine(Summary::empty()), part, "{part:?} + empty");
    }
    assert_eq!(Summary::empty().combine(Summary::empty()), Summary::empty());
}

#[test]
fn summarise_all_agrees_with_the_pixels() {
    let prints = develop_all(&batch(40));
    assert_eq!(summarise_all(&prints), by_hand(&prints));
}

#[test]
fn summaries_of_two_halves_combine_into_the_whole() {
    let prints = develop_all(&batch(9));
    let whole = summarise_all(&prints);
    for split in 0..=prints.len() {
        let (front, back) = prints.split_at(split);
        assert_eq!(
            summarise_all(front).combine(summarise_all(back)),
            whole,
            "the first {split} prints and the rest"
        );
    }
}

#[test]
fn summarise_all_of_no_prints_is_empty() {
    assert_eq!(summarise_all(&[]), Summary::empty());
}

#[test]
fn total_ink_adds_up_the_ink_of_every_print() {
    let prints = develop_all(&batch(30));
    let mut expected = 0;
    for print in &prints {
        expected += print.ink();
    }
    assert_eq!(total_ink(&prints), expected);
    assert_eq!(total_ink(&[]), 0);
}
