//! Rule 5 as a `deny.toml`. Four tests read the file as text; two run
//! cargo-deny with it, where cargo-deny is installed, against the pull
//! request's crates and against crates that rule 5 accepts.

mod common;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The licences rule 5 accepts, as SPDX identifiers.
const RULE_5_LICENCES: &[&str] = &[
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Zlib",
];

fn workspace() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// `deny.toml` with its comments taken out, line by line.
fn deny_toml() -> Vec<String> {
    let path = workspace().join("deny.toml");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("there's no deny.toml next to Cargo.toml yet"));
    text.lines().map(without_comment).collect()
}

/// `line` up to a `#` that isn't inside a string.
fn without_comment(line: &str) -> String {
    let mut kept = String::new();
    let mut quote = None;
    let mut escaped = false;
    for c in line.chars() {
        match quote {
            Some(q) => {
                if escaped {
                    escaped = false;
                } else if c == '\\' && q == '"' {
                    escaped = true;
                } else if c == q {
                    quote = None;
                }
            }
            None if c == '#' => break,
            None if c == '"' || c == '\'' => quote = Some(c),
            None => {}
        }
        kept.push(c);
    }
    kept
}

/// What `deny.toml` holds under the table `[name]` (not its sub-tables),
/// with every space taken out and `'` read as `"`, so that `a = 'b'` and
/// `a="b"` read the same.
fn table(name: &str) -> String {
    let mut inside = false;
    let mut body = String::new();
    for line in deny_toml() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            let header: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
            inside = header == format!("[{name}]");
            continue;
        }
        if inside {
            body.extend(trimmed.chars().filter(|c| !c.is_whitespace()));
            body.push('\n');
        }
    }
    body.replace('\'', "\"")
}

#[test]
fn deny_toml_bans_the_two_crates() {
    let bans = table("bans");
    for name in ["glyhpspan", "hueprobe"] {
        assert!(
            bans.contains(&format!("\"{name}\"")) || bans.contains(&format!("\"{name}@")),
            "the [bans] table in deny.toml doesn't name `{name}`: ban it with an entry in \
             `deny`, its name in quotes"
        );
    }
}

#[test]
fn deny_toml_allows_rule_5s_licences_and_no_gpl() {
    let licenses = table("licenses");
    for licence in RULE_5_LICENCES {
        assert!(
            licenses.contains(&format!("\"{licence}\"")),
            "the [licenses] table in deny.toml doesn't allow `{licence}`, one of the licences \
             rule 5 accepts"
        );
    }
    for line in deny_toml() {
        assert!(
            !line.contains("GPL"),
            "deny.toml mentions a GPL licence outside a comment, in `{}`. Rule 5 accepts none \
             of them, for any crate",
            line.trim()
        );
    }
}

#[test]
fn deny_toml_refuses_other_registries_and_git() {
    let sources = table("sources");
    for key in ["unknown-registry", "unknown-git"] {
        assert!(
            sources.contains(&format!("{key}=\"deny\"")),
            "the [sources] table in deny.toml doesn't set `{key} = \"deny\"`, so a crate from \
             there would only be a warning"
        );
    }
}

#[test]
fn the_vendored_crates_are_as_their_authors_wrote_them() {
    common::vendor_is_untouched();
}

/// The cargo running these tests, which finds cargo-deny as `cargo deny`.
fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
}

/// Whether `cargo deny` runs here. Where it doesn't, the test that asked
/// passes having checked only that there's a `deny.toml`, and says so in
/// output the runner shows only for a failed test.
fn cargo_deny_is_installed() -> bool {
    let installed = Command::new(cargo())
        .args(["deny", "--version"])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);
    if !installed {
        eprintln!(
            "cargo-deny isn't installed, so this test ran nothing: only the tests that read \
             deny.toml as text checked your policy"
        );
    }
    installed
}

/// A diagnostic cargo-deny reported: its code, its severity and the crate
/// it's about.
#[derive(Debug)]
struct Diagnostic {
    code: String,
    severity: String,
    krate: String,
}

/// The text in `line` after `key` up to the next `"`.
fn field(line: &str, key: &str) -> String {
    line.split_once(key)
        .and_then(|(_, rest)| rest.split('"').next())
        .unwrap_or_default()
        .to_string()
}

/// Runs cargo-deny with the workspace's `deny.toml` on the package in
/// `fixture`, and gives back what it reported, its output for a failure
/// message, and whether it passed.
fn cargo_deny(fixture: &Path) -> (Vec<Diagnostic>, String, bool) {
    let output = Command::new(cargo())
        .current_dir(fixture)
        .arg("deny")
        .args(["--offline", "--format", "json", "--color", "never"])
        .arg("--manifest-path")
        .arg(fixture.join("Cargo.toml"))
        .arg("--config")
        .arg(workspace().join("deny.toml"))
        .args(["check", "licenses", "bans", "sources"])
        .output()
        .expect("running cargo deny");
    let text = String::from_utf8_lossy(&output.stderr).into_owned();
    let diagnostics = text
        .lines()
        .filter(|line| line.contains("\"type\":\"diagnostic\""))
        .map(|line| Diagnostic {
            code: field(line, "\"code\":\""),
            severity: field(line, "\"severity\":\""),
            krate: field(line, "\"Krate\":{\"name\":\""),
        })
        .collect();
    (diagnostics, text, output.status.success())
}

/// A folder of its own under the system's temporary folder, empty.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hourline-deny-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("a scratch folder");
    dir
}

/// A package at `dir` with `dependencies` as its `[dependencies]` table and
/// a workspace of its own.
fn package(dir: &Path, name: &str, license: &str, dependencies: &str) {
    fs::create_dir_all(dir.join("src")).expect("a package folder");
    fs::write(dir.join("src/lib.rs"), "").expect("src/lib.rs");
    fs::write(
        dir.join("Cargo.toml"),
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
             license = \"{license}\"\n\n[dependencies]\n{dependencies}\n[workspace]\n"
        ),
    )
    .expect("Cargo.toml");
}

/// `path` as a TOML literal string.
fn literal(path: &Path) -> String {
    format!("'{}'", path.display())
}

#[test]
fn with_cargo_deny_the_policy_turns_down_the_pull_request() {
    deny_toml();
    if !cargo_deny_is_installed() {
        return;
    }
    // A package that depends on tabwright as hourline-report did, with the
    // pull request's .cargo/config.toml for fillchar.
    let dir = scratch("pull-request");
    let vendor = common::vendor();
    package(
        &dir,
        "pull-request-190",
        "MIT OR Apache-2.0",
        &format!(
            "tabwright = {{ path = {}, version = \"0.6\" }}\n",
            literal(&vendor.join("tabwright"))
        ),
    );
    fs::create_dir_all(dir.join(".cargo")).expect(".cargo");
    fs::write(
        dir.join(".cargo/config.toml"),
        format!(
            "[registries.wharf]\nindex = \"sparse+https://wharf.example.org/index/\"\n\n\
             [source.wharf]\nregistry = \"sparse+https://wharf.example.org/index/\"\n\
             replace-with = \"vendored-wharf\"\n\n\
             [source.vendored-wharf]\ndirectory = {}\n",
            literal(&vendor.join("wharf"))
        ),
    )
    .expect(".cargo/config.toml");

    let (diagnostics, output, _) = cargo_deny(&dir);
    let _ = fs::remove_dir_all(&dir);
    let wanted = [
        ("rejected", "softhyphen", "its licence"),
        ("banned", "glyhpspan", "a ban"),
        ("banned", "hueprobe", "a ban"),
        ("source-not-allowed", "fillchar", "where it comes from"),
    ];
    for (code, krate, reason) in wanted {
        assert!(
            diagnostics
                .iter()
                .any(|d| d.code == code && d.krate == krate && d.severity == "error"),
            "with your deny.toml, cargo-deny doesn't turn `{krate}` down for {reason} (an \
             error `{code}`, not a warning). What it reported:\n{output}"
        );
    }
}

#[test]
fn with_cargo_deny_the_policy_accepts_what_rule_5_accepts() {
    deny_toml();
    if !cargo_deny_is_installed() {
        return;
    }
    // One crate under each licence rule 5 accepts, and a package like
    // hourline's own that depends on them all.
    let dir = scratch("accepted");
    let mut dependencies = String::new();
    for licence in RULE_5_LICENCES {
        let name = format!("under-{}", licence.to_lowercase().replace('.', "-"));
        let crate_dir = dir.join(&name);
        package(&crate_dir, &name, licence, "");
        dependencies.push_str(&format!(
            "{name} = {{ path = {}, version = \"0.1.0\" }}\n",
            literal(&crate_dir)
        ));
    }
    let root = dir.join("app");
    package(&root, "accepted-app", "MIT OR Apache-2.0", &dependencies);

    let (diagnostics, output, passed) = cargo_deny(&root);
    let _ = fs::remove_dir_all(&dir);
    let errors: Vec<&Diagnostic> = diagnostics
        .iter()
        .filter(|d| d.severity == "error")
        .collect();
    assert!(
        errors.is_empty(),
        "with your deny.toml, cargo-deny turns down crates that rule 5 accepts: {errors:?}. \
         What it reported:\n{output}"
    );
    assert!(
        passed,
        "cargo-deny didn't pass crates that rule 5 accepts. What it reported:\n{output}"
    );
}
