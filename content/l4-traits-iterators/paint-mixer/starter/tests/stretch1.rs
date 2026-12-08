use l4_paint_mixer::stretch1::{from_till, OutOfRange, LARGEST_CODE};
use l4_paint_mixer::Rgb;

#[test]
fn a_packed_code_unpacks_into_its_channels() {
    assert_eq!(Rgb::try_from(0xff8800), Ok(Rgb::from((255, 136, 0))));
    assert_eq!(Rgb::try_from(0x123456), Ok(Rgb::from((0x12, 0x34, 0x56))));
    assert_eq!(Rgb::try_from(0), Ok(Rgb::from((0, 0, 0))));
}

#[test]
fn the_largest_code_is_white() {
    assert_eq!(LARGEST_CODE, 0xffffff);
    assert_eq!(Rgb::try_from(LARGEST_CODE), Ok(Rgb::from((255, 255, 255))));
}

#[test]
fn a_code_bigger_than_white_is_out_of_range() {
    assert_eq!(Rgb::try_from(0x1000000), Err(OutOfRange(0x1000000)));
    assert_eq!(Rgb::try_from(u32::MAX), Err(OutOfRange(u32::MAX)));
}

#[test]
fn try_into_works_from_the_code_side() {
    let good: u32 = 0x00ff00;
    let colour: Result<Rgb, OutOfRange> = good.try_into();
    assert_eq!(colour, Ok(Rgb::from((0, 255, 0))));

    let bad: u32 = 0xff000000;
    let colour: Result<Rgb, OutOfRange> = bad.try_into();
    assert_eq!(colour, Err(OutOfRange(0xff000000)));
}

#[test]
fn packing_then_unpacking_gives_the_same_colour() {
    let teal = Rgb::from((0, 128, 128));
    assert_eq!(Rgb::try_from(u32::from(teal)), Ok(teal));
}

#[test]
fn from_till_reads_every_code_or_stops_at_the_first_bad_one() {
    assert_eq!(
        from_till(&[0xff0000, 0x0000ff]),
        Ok(vec![Rgb::from((255, 0, 0)), Rgb::from((0, 0, 255))])
    );
    assert_eq!(
        from_till(&[0xff0000, 0x2000000, 0x3000000]),
        Err(OutOfRange(0x2000000))
    );
    assert_eq!(from_till(&[]), Ok(vec![]));
}
