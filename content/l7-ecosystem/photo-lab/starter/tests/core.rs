mod common;

use common::{batch, photo};
use l7_photo_lab::{develop, develop_all, Print};

#[test]
fn develops_each_photo_as_develop_does() {
    let photos = batch(12);
    let prints = develop_all(&photos);
    assert_eq!(prints.len(), photos.len(), "one print for each photo");
    for (photo, print) in photos.iter().zip(&prints) {
        assert_eq!(
            print,
            &develop(photo),
            "the print of {} should be what develop makes of it",
            photo.name
        );
    }
}

#[test]
fn prints_come_back_in_the_order_of_the_photos() {
    // The biggest photos come first, so the later, smaller ones are
    // finished first when more than one thread is working.
    let photos = batch(120);
    let names: Vec<String> = develop_all(&photos)
        .into_iter()
        .map(|print| print.name)
        .collect();
    let expected: Vec<String> = photos.iter().map(|photo| photo.name.clone()).collect();
    assert_eq!(names, expected, "prints in the same order as the photos");
}

#[test]
fn an_empty_batch_gives_no_prints() {
    assert_eq!(develop_all(&[]), Vec::<Print>::new());
}

#[test]
fn a_batch_of_one_gives_one_print() {
    let photos = vec![photo(7, "harbour", 30, 20, 4)];
    assert_eq!(develop_all(&photos), vec![develop(&photos[0])]);
}

#[test]
fn prints_keep_each_photos_order_and_size() {
    let photos = batch(25);
    for (photo, print) in photos.iter().zip(develop_all(&photos)) {
        assert_eq!(print.order, photo.order, "{}'s order number", photo.name);
        assert_eq!(
            (print.width, print.height, print.pixels.len()),
            (photo.width, photo.height, photo.pixels.len()),
            "{}'s size",
            photo.name
        );
    }
}

#[test]
fn developing_stretches_the_levels_and_softens() {
    // Three shades in a row: stretched to black, mid-grey and white, then
    // each averaged with its neighbours.
    let photos = vec![l7_photo_lab::Photo::new(
        1,
        "strip",
        3,
        1,
        vec![50, 100, 150],
    )];
    assert_eq!(develop_all(&photos)[0].pixels, vec![63, 127, 191]);
}
