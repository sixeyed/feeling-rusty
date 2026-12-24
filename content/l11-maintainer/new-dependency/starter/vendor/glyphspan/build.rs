//! Turns `data/wide.txt` into the table `src/lib.rs` includes.

use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=data/wide.txt");

    let text = fs::read_to_string("data/wide.txt").expect("data/wide.txt");
    let mut table = String::from("static WIDE: &[(u32, u32)] = &[\n");
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (first, last) = line.split_once("..").expect("a range written first..last");
        table.push_str(&format!("    (0x{first}, 0x{last}),\n"));
    }
    table.push_str("];\n");

    let out = env::var_os("OUT_DIR").expect("cargo sets OUT_DIR");
    fs::write(Path::new(&out).join("wide.rs"), table).expect("writing wide.rs");
}
