#![allow(dead_code)]

//! The scanner's test inputs: labels like the ones the depot sees, with a
//! few random changes made to most of them. The randomness comes from a
//! small generator seeded with a number, so the same seed always makes the
//! same inputs, on every machine.

/// The seed the stages use.
pub const SEED: u64 = 6;

/// How many inputs a scan tries.
pub const SCAN: usize = 1000;

/// `count` inputs made from `seed`. The first is always a whole, unchanged
/// label; the rest are labels with up to four changes each: a character
/// swapped for an accented letter, a symbol or a space, a character put in
/// or taken out, a line dropped, repeated or swapped, the text cut short,
/// or a byte set to anything at all (which may leave bytes that aren't
/// UTF-8). One in twenty is no label at all, only random bytes.
pub fn scanner_inputs(seed: u64, count: usize) -> Vec<Vec<u8>> {
    let mut random = Random::new(seed);
    let mut inputs = Vec::with_capacity(count);
    for n in 0..count {
        if n == 0 {
            inputs.push(label_text(&mut random).into_bytes());
        } else if random.below(20) == 0 {
            let length = random.below(40);
            inputs.push((0..length).map(|_| random.below(256) as u8).collect());
        } else {
            let text = label_text(&mut random);
            let changes = random.below(5);
            inputs.push(changed(text, changes, &mut random));
        }
    }
    inputs
}

/// `count` whole labels made from `seed`, with no changes: every one is a
/// label `parse_label` should read.
pub fn good_labels(seed: u64, count: usize) -> Vec<String> {
    let mut random = Random::new(seed);
    (0..count).map(|_| label_text(&mut random)).collect()
}

/// splitmix64: a tiny generator of numbers that look random, all integer
/// arithmetic, so it gives the same numbers everywhere.
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Random {
        Random(seed)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number from 0 to `n - 1`.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

const LETTERS: [&str; 5] = ["CR", "HX", "LS", "BD", "OL"];
const NAMES: [&str; 5] = [
    "Ada Lovelace",
    "Zoë Brontë",
    "Ravi Shah",
    "Mary O'Neill",
    "Tomasz Nowak",
];
const STREETS: [&str; 4] = [
    "12 Mill Lane",
    "3 Canal Wharf",
    "Flat 2, 40 Bridge Gate",
    "The Old Chapel, Back Lane",
];
const TOWNS: [&str; 4] = ["Hebden Bridge", "Todmorden", "Halifax", "Mytholmroyd"];
const POSTCODES: [&str; 4] = ["HX7 8AB", "OL14 5QR", "HX1 1QE", "HX7 5JS"];

/// Characters a change can put in: some that take more than one byte in
/// UTF-8, and some that mean something to the label's layout.
const SPICE: [char; 12] = ['é', '€', 'ß', 'ñ', '£', '—', ':', ' ', '\n', '0', 'Z', '.'];

/// A whole label, its lines in a random order now and then, with spaces
/// around the colons now and then, and a blank line now and then.
fn label_text(random: &mut Random) -> String {
    let tracking = format!("{}{:06}", random.pick(&LETTERS), random.below(1_000_000));
    let weight = random.below(30_000);
    let mut lines = vec![
        ("tracking", tracking),
        ("name", random.pick(&NAMES).to_string()),
        ("street", random.pick(&STREETS).to_string()),
        ("town", random.pick(&TOWNS).to_string()),
        ("postcode", random.pick(&POSTCODES).to_string()),
        (
            "weight",
            format!("{}.{:03}kg", weight / 1000, weight % 1000),
        ),
    ];
    if random.below(4) == 0 {
        for i in (1..lines.len()).rev() {
            let j = random.below(i + 1);
            lines.swap(i, j);
        }
    }
    let mut text = String::new();
    for (key, value) in lines {
        match random.below(6) {
            0 => text.push_str(&format!("  {key} :  {value}  \n")),
            1 => text.push_str(&format!("{key}: {value}\n\n")),
            _ => text.push_str(&format!("{key}: {value}\n")),
        }
    }
    text
}

/// `text` with `changes` random changes made to it.
fn changed(text: String, changes: usize, random: &mut Random) -> Vec<u8> {
    let mut chars: Vec<char> = text.chars().collect();
    let mut bytes = None;
    for _ in 0..changes {
        if chars.is_empty() {
            break;
        }
        let at = random.below(chars.len());
        match random.below(8) {
            0 | 1 => chars[at] = *random.pick(&SPICE),
            2 => chars.insert(at, *random.pick(&SPICE)),
            3 => {
                chars.remove(at);
            }
            4 => chars = with_lines_changed(&chars, random),
            5 => chars.truncate(at),
            _ => {
                let mut raw = chars.iter().collect::<String>().into_bytes();
                let byte = random.below(raw.len());
                raw[byte] = random.below(256) as u8;
                bytes = Some(raw);
                break;
            }
        }
    }
    bytes.unwrap_or_else(|| chars.iter().collect::<String>().into_bytes())
}

/// One line dropped, repeated, or swapped with another.
fn with_lines_changed(chars: &[char], random: &mut Random) -> Vec<char> {
    let text: String = chars.iter().collect();
    let mut lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return chars.to_vec();
    }
    let at = random.below(lines.len());
    match random.below(3) {
        0 => {
            lines.remove(at);
        }
        1 => lines.insert(at, lines[at]),
        _ => {
            let other = random.below(lines.len());
            lines.swap(at, other);
        }
    }
    lines.join("\n").chars().collect()
}
