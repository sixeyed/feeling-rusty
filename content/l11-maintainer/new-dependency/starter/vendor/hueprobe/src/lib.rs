//! How many colours the terminal has, found once at build time.

/// `"truecolor"`, `"256"`, `"16"` or `"none"`.
pub fn profile() -> &'static str {
    env!("HUEPROBE_PROFILE")
}
