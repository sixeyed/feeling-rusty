//! Stretch 1: the workspace keeps the version, edition, serde and lints in one place.

mod common;

use common::manifest;

#[test]
fn the_workspace_is_at_version_0_2_0() {
    assert_eq!(env!("CARGO_PKG_VERSION"), "0.2.0");
    let root = manifest("Cargo.toml");
    assert!(
        root.says("workspace.package.version", "0.2.0"),
        "{} should set version = \"0.2.0\" in [workspace.package]",
        root.file()
    );
}

#[test]
fn both_packages_take_their_version_from_the_workspace() {
    for file in ["Cargo.toml", "crates/geo/Cargo.toml"] {
        let m = manifest(file);
        assert!(
            m.says("package.version.workspace", "true"),
            "{file} should take its version from the workspace"
        );
    }
}

#[test]
fn both_packages_take_their_edition_from_the_workspace() {
    let root = manifest("Cargo.toml");
    assert!(root.has("workspace.package.edition"));
    for file in ["Cargo.toml", "crates/geo/Cargo.toml"] {
        let m = manifest(file);
        assert!(
            m.says("package.edition.workspace", "true"),
            "{file} should take its edition from the workspace"
        );
    }
}

#[test]
fn both_packages_take_serde_from_the_workspace() {
    let root = manifest("Cargo.toml");
    assert!(
        root.has("workspace.dependencies.serde"),
        "Cargo.toml should list serde in [workspace.dependencies]"
    );
    for file in ["Cargo.toml", "crates/geo/Cargo.toml"] {
        let m = manifest(file);
        assert!(
            m.says("dependencies.serde.workspace", "true"),
            "{file} should take serde from the workspace"
        );
    }
}

#[test]
fn both_packages_follow_the_workspace_lints() {
    let root = manifest("Cargo.toml");
    assert!(
        root.has("workspace.lints"),
        "Cargo.toml should keep the house rules in [workspace.lints]"
    );
    for file in ["Cargo.toml", "crates/geo/Cargo.toml"] {
        let m = manifest(file);
        assert!(
            m.says("lints.workspace", "true"),
            "{file} should follow the workspace's lints"
        );
    }
}
