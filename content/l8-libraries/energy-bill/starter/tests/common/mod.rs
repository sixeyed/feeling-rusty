use std::path::PathBuf;

/// Compares `actual` with the snapshot file `tests/snapshots/<name>`, and
/// panics with a line-by-line difference if they don't match. Line endings,
/// spaces at the ends of lines and blank lines at the end don't count.
pub fn assert_snapshot(name: &str, actual: &str) {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "snapshots", name]
        .iter()
        .collect();
    let snapshot = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("couldn't read the snapshot {}: {e}", path.display()));
    let expected = lines_of(&snapshot);
    let output = lines_of(actual);
    if expected != output {
        panic!(
            "the output doesn't match the snapshot {}\n\n\
             - is a line only in the snapshot, + is a line only in the output:\n\n{}\n\
             If the output is what you meant, put it in the snapshot:\n\n{}\n",
            path.display(),
            difference(&expected, &output),
            output.join("\n")
        );
    }
}

/// The lines of `text`, each without its line ending or the spaces after it,
/// and without blank lines at the end.
fn lines_of(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    while lines.last() == Some(&"") {
        lines.pop();
    }
    lines
}

/// Every line of `old` and `new`, in order: a line in both starts with two
/// spaces, one only in `old` with "- ", and one only in `new` with "+ ".
/// It keeps as many lines in common as it can (a longest common subsequence),
/// so one changed line shows as one change.
fn difference(old: &[&str], new: &[&str]) -> String {
    // common[i][j] is how many lines old[i..] and new[j..] have in common.
    let mut common = vec![vec![0; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            common[i][j] = if old[i] == new[j] {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut out = String::new();
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old[i] == new[j] {
            out += &format!("  {}\n", old[i]);
            i += 1;
            j += 1;
        } else if i < old.len() && (j == new.len() || common[i + 1][j] >= common[i][j + 1]) {
            out += &format!("- {}\n", old[i]);
            i += 1;
        } else {
            out += &format!("+ {}\n", new[j]);
            j += 1;
        }
    }
    out
}
