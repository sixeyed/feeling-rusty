//! Photos for the tests to develop.

use l7_photo_lab::Photo;

/// A photo for order `order`, `width` by `height`, with a pattern of shades
/// that `seed` changes, so that no two photos with different seeds are alike.
/// Every pixel is between 20 and 219, so developing it changes it.
pub fn photo(order: u32, name: &str, width: usize, height: usize, seed: usize) -> Photo {
    let mut pixels = Vec::new();
    for y in 0..height {
        for x in 0..width {
            pixels.push(((x * 7 + y * 13 + seed * 31) % 200 + 20) as u8);
        }
    }
    Photo::new(order, name, width, height, pixels)
}

/// A batch of `count` photos called `photo-0`, `photo-1` and so on, of
/// different sizes, the biggest first, for orders 1 to 5 in turn.
pub fn batch(count: usize) -> Vec<Photo> {
    let mut photos = Vec::new();
    for i in 0..count {
        let side = 8 + (count - i) * 40 / count;
        let order = (i % 5) as u32 + 1;
        photos.push(photo(order, &format!("photo-{i}"), side + 3, side, i));
    }
    photos
}
