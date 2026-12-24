//! The msrv job. The `clippy` check runs clippy with the `rust-version` in
//! Cargo.toml, so its `incompatible_msrv` lint holds the code to it; these
//! tests check that the promise is still 1.74, in Cargo.toml and in CI.

mod common;

use common::{assert_job_runs, assert_no_lint_switched_off, output, project_file, MANIFESTS};

/// The lines of the table `[name]` in `manifest`, trimmed, with comments
/// and blank lines left out.
fn table(manifest: &str, name: &str) -> Vec<String> {
    let heading = format!("[{name}]");
    project_file(manifest)
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != heading)
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// `line` with its spaces taken out, so `a = "b"` and `a="b"` read the same.
fn tight(line: &str) -> String {
    line.split_whitespace().collect()
}

#[test]
fn the_workspace_still_promises_rust_1_74() {
    let package = table("Cargo.toml", "workspace.package");
    let versions: Vec<String> = package
        .iter()
        .map(|line| tight(line))
        .filter(|line| line.starts_with("rust-version"))
        .collect();
    assert_eq!(
        versions,
        ["rust-version=\"1.74\""],
        "CONTRIBUTING.md: the minimum supported Rust version is 1.74, set once in \
         [workspace.package], and it isn't raised without agreeing it on an issue first"
    );
}

#[test]
fn every_crate_takes_its_rust_version_from_the_workspace() {
    for manifest in MANIFESTS {
        let versions: Vec<String> = table(manifest, "package")
            .iter()
            .map(|line| tight(line))
            .filter(|line| line.starts_with("rust-version"))
            .collect();
        assert_eq!(
            versions,
            ["rust-version.workspace=true"],
            "{manifest} should take its rust-version from the workspace, as every crate did"
        );
    }
}

#[test]
fn the_msrv_job_still_holds_the_code_to_1_74() {
    assert_job_runs(
        "msrv",
        &[
            "CLIPPY_CONF_DIR: .github/msrv",
            "cargo clippy --workspace --all-targets -- -A clippy::all -D clippy::incompatible_msrv",
            "rustup toolchain install 1.74 --profile minimal",
            "cargo +1.74 check --workspace --all-targets",
        ],
    );
    let settings: Vec<String> = project_file(".github/msrv/clippy.toml")
        .lines()
        .map(tight)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    assert_eq!(
        settings,
        ["msrv=\"1.74\""],
        ".github/msrv/clippy.toml is the version CI holds the code to, and it is 1.74"
    );
}

#[test]
fn tags_are_still_listed_alphabetically_with_their_totals() {
    let sheet = "\
2026-11-02
1h        internal  #zebra
15m       internal  #kiwi
30m       internal  #apple #mango
2026-11-03
45m       internal  #lime #kiwi
2h        internal  #fig
10m       internal  #banana
5m        internal  #cherry #apple
";
    assert_eq!(
        output(&["tags", "-"], sheet),
        "#apple   2 entries     35m\n\
         #banana  1 entry       10m\n\
         #cherry  1 entry        5m\n\
         #fig     1 entry    2h 00m\n\
         #kiwi    2 entries  1h 00m\n\
         #lime    1 entry       45m\n\
         #mango   1 entry       30m\n\
         #zebra   1 entry    1h 00m\n"
    );
}

#[test]
fn no_lint_is_switched_off() {
    assert_no_lint_switched_off();
}
