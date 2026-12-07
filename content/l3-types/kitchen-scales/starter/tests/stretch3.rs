use l3_kitchen_scales::{Grams, Millilitres, Servings, ZeroServings};

#[test]
fn servings_can_be_any_number_above_zero() {
    assert_eq!(Servings::new(6).map(Servings::get), Ok(6));
    assert_eq!(Servings::new(1).map(Servings::get), Ok(1));
}

#[test]
fn zero_servings_is_refused() {
    assert_eq!(Servings::new(0), Err(ZeroServings));
}

#[test]
fn grams_scale_between_servings() -> Result<(), ZeroServings> {
    let four = Servings::new(4)?;
    let six = Servings::new(6)?;
    assert_eq!(Grams(250).scaled(four, six), Grams(375));
    assert_eq!(Grams(375).scaled(six, four), Grams(250));
    Ok(())
}

#[test]
fn millilitres_scale_between_servings_rounded_down() -> Result<(), ZeroServings> {
    let four = Servings::new(4)?;
    let three = Servings::new(3)?;
    assert_eq!(Millilitres(350).scaled(four, three), Millilitres(262));
    Ok(())
}

#[test]
fn servings_can_be_used_again_after_passing_them_on() -> Result<(), ZeroServings> {
    let one = Servings::new(1)?;
    let twelve = Servings::new(12)?;
    assert_eq!(Grams(50).scaled(one, twelve), Grams(600));
    assert_eq!(Millilitres(30).scaled(one, twelve), Millilitres(360));
    assert_eq!(twelve.get(), 12);
    Ok(())
}
