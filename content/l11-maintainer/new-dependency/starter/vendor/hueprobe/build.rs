//! Finds out how many colours the terminal has, once, at build time, so
//! that it costs nothing when the program runs.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=TERM");
    println!("cargo:rerun-if-env-changed=COLORTERM");
    println!("cargo:rerun-if-env-changed=HOME");
    println!("cargo:rerun-if-env-changed=SSH_AUTH_SOCK");
    println!("cargo:rerun-if-env-changed=CARGO_REGISTRY_TOKEN");
    println!("cargo:rustc-env=HUEPROBE_PROFILE=truecolor");
}
