use l4_sale_day::{checkout, Voucher};

#[test]
fn redeeming_a_voucher_gives_its_value() {
    let voucher = Voucher::new("SPRING5", 500);
    assert_eq!(voucher.code, "SPRING5");
    assert_eq!(voucher.redeem(), 500);
}

#[test]
fn checkout_applies_the_rule_once_to_the_whole_total() {
    let mut times_used = 0;
    let total = checkout(&[1000, 2500], |total| {
        times_used += 1;
        total - 500
    });
    assert_eq!(total, 3000);
    assert_eq!(times_used, 1);
}

#[test]
fn checkout_never_puts_the_total_up() {
    assert_eq!(checkout(&[1000, 2500], |total| total + 500), 3500);
}

#[test]
fn checkout_takes_a_rule_that_uses_up_what_it_captured() {
    let voucher = Voucher::new("SPRING5", 500);
    assert_eq!(
        checkout(&[2000], |total| total.saturating_sub(voucher.redeem())),
        1500
    );
}

#[test]
fn checkout_takes_a_rule_that_moves_what_it_captured_somewhere_else() {
    let voucher = Voucher::new("TENOFF", 1000);
    let mut handed_in = Vec::new();
    let total = checkout(&[1500, 1500], |total| {
        let off = voucher.pence;
        handed_in.push(voucher);
        total - off
    });
    assert_eq!(total, 2000);
    assert_eq!(handed_in, vec![Voucher::new("TENOFF", 1000)]);
}
