<!-- stage: core -->
Why pence in a `u32` rather than pounds in an `f64`? Floats store binary fractions, and most decimal fractions don't have an exact binary form. In Rust, `0.1 + 0.2` prints as `0.30000000000000004` and `0.1 + 0.2 == 0.3` is `false`. Add up a day of sales like that and the till is out by a penny for no reason anyone can explain. Whole pence in an integer are exact. The decimal point is only decoration, added at the moment of printing.

That makes `format_price` a job for `/` and `%`: 1250 is 12 whole pounds with 50 pence left over.

```rust
const NAME_WIDTH: usize = 20;
const PRICE_WIDTH: usize = 8;

pub fn format_price(pence: u32) -> String {
    format!("{}.{:02}", pence / 100, pence % 100)
}

pub fn format_line(name: &str, pence: u32) -> String {
    let price = format_price(pence);
    format!("{name:<NAME_WIDTH$}{price:>PRICE_WIDTH$}")
}
```

Everything after the `:` in a placeholder is formatting. `{:02}` means "at least 2 wide, padded with zeros", which is what turns 5 pence into `05`. Leave it out and 305 prints as `3.5`, the most common mistake here.

`{name:<20}` is left-aligned in 20 characters and `{price:>8}` is right-aligned in 8; the solution names those widths as constants, and `NAME_WIDTH$` is how you tell `format!` to read a width from a constant or variable instead of a literal number. Writing `{name:<20}{price:>8}` is just as correct. Putting a name before the colon, as in `{name:...}`, uses the variable of that name directly.

The price has to be formatted as a whole before it is aligned. If you write the pounds and pence as separate right-aligned pieces, the padding ends up between them.

Notice the two text types. `name` comes in as `&str`: borrowed text that someone else owns and you may only read. `format!` builds brand new text, so it hands back a `String`, which the caller then owns. "Borrow to read, return what you made" is the usual shape for a function like this.

<!-- stage: stretch1 -->
A `String` can grow, so the plan is to make one and keep adding lines.

```rust
const LINE_WIDTH: usize = NAME_WIDTH + PRICE_WIDTH;

pub fn format_receipt(shop: &str, items: &[(&str, u32)]) -> String {
    let title = format!(" {shop} ");
    let mut receipt = format!("{title:=^LINE_WIDTH$}\n");
    let mut total = 0;
    for (name, pence) in items {
        receipt.push_str(&format_line(name, *pence));
        receipt.push('\n');
        total += pence;
    }
    receipt.push_str(&"-".repeat(LINE_WIDTH));
    receipt.push('\n');
    receipt.push_str(&format_line("TOTAL", total));
    receipt.push('\n');
    receipt
}
```

The header uses two more pieces of the format mini-language. `^` centres, and a character placed before the alignment replaces the space as padding, so `{:=^28}` means "centred in 28, filled with `=`". When the leftover space is odd, Rust puts the extra one on the right, which is what the brief asked for. The spaces around the shop name have to be part of the text being centred, so they are added first in `title`.

`push_str` wants a `&str`, and `format_line` returns a `String`. Putting `&` in front borrows the `String` as a `&str` just long enough to copy its text in. Going the other way needs real work: a `&str` only becomes a `String` by copying, with `.to_string()` or `String::from`. `push` takes a single `char`, written with single quotes; `"\n"` in double quotes is a `&str` and would need `push_str`.

Looping over a borrowed list gives you borrowed items, so `pence` is a reference to a `u32`. `*pence` follows the reference to get the number.

Alternatives: `receipt += &line;` does the same as `push_str`, and `format!("{:-<28}", "")` pads an empty string with dashes to make the rule. Common slips are forgetting the newline after the total, using `println!` (the function must return the text, not print it), and centring the name before adding the spaces round it.

<!-- stage: stretch2 -->
The scales give you a float, and the goal is to get out of float-land in one step and stay out.

```rust
pub fn weighed_price(kilos: f64, pence_per_kilo: u32) -> u32 {
    (kilos * f64::from(pence_per_kilo)).round() as u32
}

pub fn format_weighed_line(name: &str, kilos: f64, pence_per_kilo: u32) -> String {
    let label = format!("{name} {kilos:.3}kg");
    format_line(&label, weighed_price(kilos, pence_per_kilo))
}
```

Rust won't multiply an `f64` by a `u32`, so the integer is converted first. `f64::from` is allowed because every `u32` has an exact `f64` value.

The trap is the trip back. `1.15 * 100.0` is not 115: it comes out as `114.99999999999999`, because 1.15 has no exact binary form. `as u32` on a float drops the fraction, giving 114, and the shop loses a penny on every bag of carrots. `.round()` goes to the nearest whole number first (halves go away from zero, so 99.5 becomes 100), and then the cast has nothing to throw away. Rounding once, at the point where the float becomes pence, is the whole discipline of handling money: after this line everything is integers again.

For the float in the label, `{:.3}` is a precision: exactly three digits after the point, rounded, with zeros added if needed, so `0.4` prints as `0.400`. Compare that with `{:02}` from the core stage: a number after a dot is precision, a number without one is width.

The left column is made of three pieces, and a width only applies to one placeholder. So make the pieces into one `String` first, then reuse `format_line` to do the alignment. `&label` lends that `String` to a function expecting `&str`, the same move as `push_str` in the last stage. Reusing `format_line` also means this line picks up any later improvement to it for free.

A mistake to avoid: formatting the price from the float directly with `{:.2}`. It looks right for one item, but the receipt total is added up from pence, and the two can disagree.

<!-- stage: stretch3 -->
Both fixes live inside the curly brackets.

```rust
pub fn format_line(name: &str, pence: u32) -> String {
    let price = format_price(pence);
    format!("{name:<NAME_WIDTH$.NAME_WIDTH$}{price:>PRICE_WIDTH$}")
}

pub fn audit_line(name: &str, pence: u32) -> String {
    format!("item={name:?} pence={pence}")
}
```

With literal numbers, the name's placeholder is `{name:<20.20}`. On a float, precision means decimal places. On text it means "at most this many characters". Width is a minimum and precision is a maximum, so setting both to 20 gives exactly 20: short names are padded, long ones are cut.

If your core solution used `format!`, the accented names already worked, because widths and precisions count characters. The people caught by that test are those who padded by hand with something like `20 - name.len()`. A `String` is stored as UTF-8 bytes and `len()` counts bytes: `"Crème fraîche".len()` is 15, though it has 13 characters. Slicing has the same problem: `&name[..20]` cuts at a byte position and panics if that lands in the middle of a character. `name.chars().count()` counts characters if you ever need the number. (Even that isn't the last word on width: some characters, such as emoji, take two columns on a screen. A real receipt printer has its own rules.)

`{}` and `{:?}` are two different views of a value. `{}` is the display form, for the person reading the receipt. `{:?}` is the debug form, for the programmer: for text it adds the quotes and escapes anything that would be confusing, so a name containing a newline can't split one log entry into two. Numbers look the same either way, which is why `{pence}` and `{pence:?}` give the same result. Not every type has a display form, but nearly every type has a debug form, so `{:?}` is what you reach for when printing something to see what's in it.

The tests write the expected text as `r#"..."#`. That is a raw string: backslashes and quotes inside it are taken literally, which is handy for text that is itself full of escapes.
