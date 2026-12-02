<!-- stage: core -->
A price has two parts, and you already know two integer operators that pull them apart. For the line, think of it as two columns side by side, each with its own width and its own alignment.

---

`format!` works like `println!` but gives you the `String` instead of printing it. Inside the `{}` you can ask for a width, an alignment and a padding character: `{:>8}` is right-aligned in 8 characters, `{:<20}` is left-aligned in 20, and `{:02}` pads a number to 2 digits with a zero.

---

`format_price` is one `format!` with two placeholders: `pence / 100` printed plainly, a dot, and `pence % 100` printed with `{:02}`. `format_line` is another `format!` with two placeholders: the name with `{:<20}` and the result of calling `format_price(pence)` with `{:>8}`. Format the price as a whole first; you can't right-align it in two pieces.

<!-- stage: stretch1 -->
You're building one long piece of text a line at a time. Start with something you can add to, and add each line as you go, keeping a running total of the pence alongside.

---

A `let mut` `String` grows with `push_str` (which takes a `&str`) and `push` (which takes a single `char`, such as `'\n'`). `format!` can centre with `^` and can pad with any character you put before the alignment: `{:*^9}` centres in 9 characters and fills with `*`. `"-".repeat(28)` makes a string of 28 dashes.

---

Build the padded name first: `format!(" {shop} ")`. Then the header is that string formatted with `{:=^28}` plus `\n`. Loop with `for (name, pence) in items`; inside, `push_str(&format_line(name, *pence))`, push a `'\n'`, and add to the total. The `&` turns the `String` you get back into the `&str` that `push_str` wants. After the loop, push the rule and `format_line("TOTAL", total)`, each followed by a newline, and return the string.

<!-- stage: stretch2 -->
Work out `1.15 * 100.0` in a test and print it with `{}`. It isn't 115. What happens to that number if you chop off everything after the decimal point?

---

You can't multiply an `f64` by a `u32`; convert the integer with `f64::from(x)` or `x as f64`. Going back, `as u32` throws away the fraction rather than rounding, so call `.round()` on the float first. For the weight, `{:.3}` prints a float with exactly three decimal places.

---

In `weighed_price`, convert the price per kilo to `f64`, multiply, call `.round()` on the product, and only then cast the result with `as u32`. For the line, don't try to do it in one `format!`: a width applies to one placeholder, and your left column is made of three pieces. Make the left column first with `format!("{name} {kilos:.3}kg")`, then pass it to the function you already have: `format_line(&label, price)`.

<!-- stage: stretch3 -->
Both parts can be done by changing what is inside the curly brackets and nothing else. You've used a `.` followed by a number on a float. What might it mean on a piece of text?

---

On a string, a precision such as `{:.5}` means "at most 5 characters", and it can be combined with a width: `{:<8.5}`. Widths and precisions count characters, whereas `.len()` on a string counts bytes, so padding you work out by hand with `len()` goes wrong on accents. For the log, `{:?}` is the debug format: for text it adds the quotes and escapes for you.

---

In `format_line`, change the name's placeholder from `{:<20}` to `{:<20.20}`: pad to at least 20, cut to at most 20. `audit_line` is a single `format!` with two placeholders: the name in debug format, the pence in the ordinary one. If you find yourself adding quote marks or replacing characters yourself, step back: `{:?}` already does it.
