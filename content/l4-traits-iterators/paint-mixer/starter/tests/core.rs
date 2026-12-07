use l4_paint_mixer::{machine_code, mix, shade, tint, Rgb};

/// Works for anything that converts into a `u32`, whatever its type.
fn as_number<T: Into<u32>>(value: T) -> u32 {
    value.into()
}

#[test]
fn rgb_from_a_tuple_takes_red_green_then_blue() {
    assert_eq!(
        Rgb::from((255, 136, 0)),
        Rgb {
            r: 255,
            g: 136,
            b: 0
        }
    );
}

#[test]
fn a_tuple_converts_into_an_rgb_with_into() {
    let orange: Rgb = (255, 136, 0).into();
    assert_eq!(orange, Rgb::from((255, 136, 0)));
}

#[test]
fn mix_takes_tuples_or_colours_and_averages_each_channel() {
    let blue = Rgb { r: 0, g: 0, b: 255 };
    assert_eq!(mix((255, 0, 0), blue), Rgb::from((127, 0, 127)));
    assert_eq!(mix(blue, blue), blue);
    assert_eq!(mix((10, 20, 31), (20, 30, 40)), Rgb::from((15, 25, 35)));
}

#[test]
fn shade_mixes_with_black_and_tint_mixes_with_white() {
    let clay = Rgb::from((200, 100, 50));
    assert_eq!(shade(clay), Rgb::from((100, 50, 25)));
    assert_eq!(tint(clay), Rgb::from((227, 177, 152)));
}

#[test]
fn a_colour_packs_into_a_u32_code() {
    let orange = Rgb::from((255, 136, 0));
    assert_eq!(u32::from(orange), 0xff8800);
    let code: u32 = orange.into();
    assert_eq!(code, 0xff8800);
    assert_eq!(machine_code(orange), 0xff8800);
}

#[test]
fn packed_codes_cover_black_to_white() {
    assert_eq!(u32::from(Rgb::from((0, 0, 0))), 0);
    assert_eq!(u32::from(Rgb::from((255, 255, 255))), 0xffffff);
    assert_eq!(as_number(Rgb::from((0x12, 0x34, 0x56))), 0x123456);
}
