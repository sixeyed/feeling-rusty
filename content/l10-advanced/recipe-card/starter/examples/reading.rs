//! Three macros from the school's old recipe book, for stretch 3.
//!
//! Read them first. Then, to try one, call it in `main` and run
//! `cargo run --example reading`.

#![allow(unused_macros)]

macro_rules! half_batch {
    ($grams:expr) => {
        $grams / 2
    };
}

macro_rules! count_steps {
    () => {
        0
    };
    ($step:tt $($rest:tt)*) => {
        1 + count_steps!($($rest)*)
    };
}

macro_rules! season {
    ($dish:expr) => {{
        let salt = 2;
        $dish + salt
    }};
}

fn main() {
    println!("Nothing here yet: call a macro in main to see what it gives.");
}
