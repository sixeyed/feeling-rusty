mod common;

use common::{args, stocked, TempDir};
use inventory::cli::{self, Command};
use inventory::{store, InventoryError};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn the_file_flag_wins_over_everything() {
    let path = store::resolve_path(
        Some(PathBuf::from("flag.json")),
        Some(OsString::from("env.json")),
    );
    assert_eq!(path, PathBuf::from("flag.json"));
}

#[test]
fn the_environment_is_used_when_there_is_no_flag() {
    assert_eq!(store::FILE_ENV_VAR, "INVENTORY_FILE");
    let path = store::resolve_path(None, Some(OsString::from("/var/stock/env.json")));
    assert_eq!(path, PathBuf::from("/var/stock/env.json"));
}

#[test]
fn falls_back_to_the_default_file() {
    assert_eq!(
        store::resolve_path(None, None),
        PathBuf::from(store::DEFAULT_FILE)
    );
    // An empty variable is what `INVENTORY_FILE= inventory list` gives you.
    assert_eq!(
        store::resolve_path(None, Some(OsString::new())),
        PathBuf::from(store::DEFAULT_FILE)
    );
}

#[test]
fn file_flag_is_parsed_ahead_of_the_command() {
    let invocation = cli::parse_invocation(&args("--file stock.json receive bolt-m8 5")).unwrap();
    assert_eq!(invocation.file, Some(PathBuf::from("stock.json")));
    assert_eq!(
        invocation.command,
        Command::Receive {
            sku: "bolt-m8".to_string(),
            quantity: 5
        }
    );
}

#[test]
fn without_the_flag_there_is_no_file() {
    let invocation = cli::parse_invocation(&args("list")).unwrap();
    assert_eq!(invocation.file, None);
    assert_eq!(invocation.command, Command::List);
}

#[test]
fn file_flag_with_nothing_after_it_is_a_usage_error() {
    let error = cli::parse_invocation(&args("--file")).unwrap_err();
    assert!(matches!(error, InventoryError::Usage(_)));
    assert_eq!(error.to_string(), "--file needs a path");

    // With a path but no command, the usual "no command" help applies.
    let error = cli::parse_invocation(&args("--file stock.json")).unwrap_err();
    assert_eq!(error.to_string(), cli::USAGE);
    assert!(cli::USAGE.contains("--file"));
    assert!(cli::USAGE.contains(store::FILE_ENV_VAR));
}

#[test]
fn resolve_path_has_a_doc_example_and_an_invocation_runs_end_to_end() {
    let source = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/store.rs"))
        .expect("read src/store.rs");
    let docs: Vec<&str> = source
        .lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with("///"))
        .collect();
    assert!(
        docs.iter().any(|line| line.starts_with("/// ```")),
        "src/store.rs should have a doc comment with a ``` example"
    );
    assert!(
        docs.iter().any(|line| line.contains("resolve_path(")),
        "the doc example should call resolve_path"
    );

    let (_dir, file) = stocked();
    let other = TempDir::new();
    let other_file = other.file("elsewhere.json");
    let line = format!("--file {} add washer-m8 Washer 10 2", other_file.display());

    let invocation = cli::parse_invocation(&args(&line)).unwrap();
    let path = store::resolve_path(invocation.file, Some(file.clone().into_os_string()));
    cli::run(invocation.command, &path).unwrap();

    assert!(store::load(&other_file).unwrap().get("washer-m8").is_some());
    assert!(store::load(&file).unwrap().get("washer-m8").is_none());
}
