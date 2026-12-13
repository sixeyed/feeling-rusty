mod behaviour;
mod docs;

use docs::{crate_file, examples};

#[test]
fn the_readme_example_checks_its_answer() {
    let readme = crate_file("README.md");
    assert!(
        examples(&readme)
            .iter()
            .any(|example| example.runs() && example.code.contains("assert")),
        "the README's quick start should check its answer with assert_eq!, not print it"
    );
}

#[test]
fn the_readme_marks_its_shell_command_as_shell() {
    let readme = crate_file("README.md");
    assert!(
        examples(&readme)
            .iter()
            .any(|example| example.code.contains("cargo add")),
        "keep the README's install instructions, the `cargo add` block"
    );
    for example in examples(&readme) {
        if example.code.contains("cargo ") {
            assert!(
                !example.runs(),
                "the README's `cargo add` block has no language, so rustdoc compiles it as Rust: \
                 mark it as sh"
            );
        }
    }
}
