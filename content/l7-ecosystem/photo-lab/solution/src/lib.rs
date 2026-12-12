//! Photo lab: develop a night's batch of scanned photos into prints.
//!
//! A photo is a grid of greyscale pixels, one byte each, row by row from the
//! top left: 0 is black and 255 is white. Developing a photo stretches its
//! levels so that its darkest pixel becomes black and its lightest white,
//! then softens it by averaging each pixel with its neighbours.

pub mod orders;
pub mod timing;

use rayon::prelude::*;

/// A scanned photo, as it arrives at the lab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Photo {
    /// The customer's order number.
    pub order: u32,
    pub name: String,
    pub width: usize,
    pub height: usize,
    /// `width * height` pixels, row by row.
    pub pixels: Vec<u8>,
}

impl Photo {
    /// Makes a photo.
    ///
    /// # Panics
    ///
    /// If there aren't exactly `width * height` pixels.
    pub fn new(order: u32, name: &str, width: usize, height: usize, pixels: Vec<u8>) -> Photo {
        assert_eq!(
            pixels.len(),
            width * height,
            "a {width} by {height} photo has {} pixels",
            width * height
        );
        Photo {
            order,
            name: name.to_string(),
            width,
            height,
            pixels,
        }
    }
}

/// A developed photo, ready to print.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Print {
    pub order: u32,
    pub name: String,
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

impl Print {
    /// How much ink the print takes: each pixel takes as much as it is
    /// darker than white, so a white pixel takes none and a black one 255.
    pub fn ink(&self) -> u64 {
        let mut ink = 0;
        for &pixel in &self.pixels {
            ink += u64::from(255 - pixel);
        }
        ink
    }
}

/// Develops one photo: stretches its levels, then softens it.
pub fn develop(photo: &Photo) -> Print {
    let levelled = stretch_levels(&photo.pixels);
    Print {
        order: photo.order,
        name: photo.name.clone(),
        width: photo.width,
        height: photo.height,
        pixels: soften(&levelled, photo.width, photo.height),
    }
}

/// Spreads the pixels out so the darkest becomes 0 and the lightest 255. A
/// photo that is all one shade stays as it is.
fn stretch_levels(pixels: &[u8]) -> Vec<u8> {
    let (Some(&darkest), Some(&lightest)) = (pixels.iter().min(), pixels.iter().max()) else {
        return Vec::new();
    };
    if darkest == lightest {
        return pixels.to_vec();
    }
    let range = u32::from(lightest - darkest);
    pixels
        .iter()
        .map(|&pixel| (u32::from(pixel - darkest) * 255 / range) as u8)
        .collect()
}

/// Replaces each pixel with the average of itself and its neighbours, the
/// nine pixels round it, or fewer at the edges.
fn soften(pixels: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut softened = Vec::with_capacity(pixels.len());
    for y in 0..height {
        for x in 0..width {
            let mut total = 0;
            let mut count = 0;
            for near_y in y.saturating_sub(1)..=(y + 1).min(height - 1) {
                for near_x in x.saturating_sub(1)..=(x + 1).min(width - 1) {
                    total += u32::from(pixels[near_y * width + near_x]);
                    count += 1;
                }
            }
            softened.push((total / count) as u8);
        }
    }
    softened
}

/// Develops every photo in the batch, in parallel.
///
/// The prints come back in the same order as the photos.
pub fn develop_all(photos: &[Photo]) -> Vec<Print> {
    photos.par_iter().map(develop).collect()
}

/// Totals for a set of prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    /// How many prints.
    pub prints: usize,
    /// How many pixels, in all the prints together.
    pub pixels: u64,
    /// The darkest pixel in any of the prints.
    pub darkest: u8,
    /// The lightest pixel in any of the prints.
    pub lightest: u8,
}

impl Summary {
    /// The summary of no prints at all. Combining it with any summary, on
    /// either side, gives that summary back.
    pub fn empty() -> Summary {
        Summary {
            prints: 0,
            pixels: 0,
            darkest: u8::MAX,
            lightest: u8::MIN,
        }
    }

    /// The summary of one print.
    pub fn of(print: &Print) -> Summary {
        Summary {
            prints: 1,
            pixels: print.pixels.len() as u64,
            darkest: print.pixels.iter().copied().min().unwrap_or(u8::MAX),
            lightest: print.pixels.iter().copied().max().unwrap_or(u8::MIN),
        }
    }

    /// The summary of the prints in `self` and in `other` together.
    ///
    /// However a set of summaries is grouped, combining them gives the same
    /// answer: `a.combine(b).combine(c)` is `a.combine(b.combine(c))`.
    pub fn combine(self, other: Summary) -> Summary {
        Summary {
            prints: self.prints + other.prints,
            pixels: self.pixels + other.pixels,
            darkest: self.darkest.min(other.darkest),
            lightest: self.lightest.max(other.lightest),
        }
    }
}

/// Summarises a batch of prints, in parallel.
pub fn summarise_all(prints: &[Print]) -> Summary {
    prints
        .par_iter()
        .map(Summary::of)
        .reduce(Summary::empty, Summary::combine)
}

/// How much ink the whole batch takes, adding up in parallel.
pub fn total_ink(prints: &[Print]) -> u64 {
    prints.par_iter().map(Print::ink).sum()
}

/// Runs `sequential` for a batch of fewer than `parallel_from` items, and
/// `parallel` for a batch of that many or more, and returns what it gives.
/// Only one of the two runs.
pub fn sequential_or_parallel<T>(
    batch: usize,
    parallel_from: usize,
    sequential: impl FnOnce() -> T,
    parallel: impl FnOnce() -> T,
) -> T {
    if batch < parallel_from {
        sequential()
    } else {
        parallel()
    }
}

/// Develops a batch, on this thread alone if it has fewer than
/// `parallel_from` photos, and in parallel otherwise. The prints come back
/// in the same order as the photos either way.
pub fn develop_batch(photos: &[Photo], parallel_from: usize) -> Vec<Print> {
    sequential_or_parallel(
        photos.len(),
        parallel_from,
        || photos.iter().map(develop).collect(),
        || develop_all(photos),
    )
}
