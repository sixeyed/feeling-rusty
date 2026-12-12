//! Times developing batches of different sizes on one thread and in
//! parallel, for thumbnails and for full-size scans. Run it with
//! optimisations on:
//!
//! ```text
//! cargo run --release --example measure
//! ```

use l7_photo_lab::timing::time_runs;
use l7_photo_lab::{develop, develop_all, Photo, Print};
use std::hint::black_box;

const RUNS: usize = 21;

/// A photo with a pattern of shades in it, so no two are alike.
fn sample(number: usize, width: usize, height: usize) -> Photo {
    let pixels = (0..width * height)
        .map(|i| ((i * 7 + number * 31) % 200 + 20) as u8)
        .collect();
    Photo::new(1, &format!("sample-{number}"), width, height, pixels)
}

/// Prints the median time to develop batches of each size, both ways.
fn measure(what: &str, width: usize, height: usize, sizes: &[usize]) {
    println!("{what}, {width} by {height}, median of {RUNS} runs:");
    for &size in sizes {
        let photos: Vec<Photo> = (0..size).map(|n| sample(n, width, height)).collect();
        let one_thread = time_runs(RUNS, || {
            black_box(&photos)
                .iter()
                .map(develop)
                .collect::<Vec<Print>>()
        });
        let parallel = time_runs(RUNS, || develop_all(black_box(&photos)));
        println!(
            "{size:>6} photos: one thread {:>12?}, parallel {:>12?}",
            one_thread.median().unwrap_or_default(),
            parallel.median().unwrap_or_default()
        );
    }
}

fn main() {
    measure("Thumbnails", 8, 8, &[1, 4, 16, 64, 256, 1024]);
    measure("Scans", 640, 480, &[1, 2, 4, 8, 16]);
}
