//! The learner's working copy of a challenge: a real cargo project on disk.

use crate::content::Challenge;
use anyhow::{Context, Result, bail};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

/// Names that are never copied, listed, or watched. Matched in any letter case,
/// because on a case-insensitive filesystem `.GIT` is the same folder as `.git`.
pub fn is_ignored_component(name: &str) -> bool {
    ["target", ".git", "Cargo.lock", ".DS_Store"]
        .iter()
        .any(|ignored| name.eq_ignore_ascii_case(ignored))
}

pub fn is_ignored_path(rel: &Path) -> bool {
    rel.components()
        .any(|c| c.as_os_str().to_str().is_some_and(is_ignored_component))
}

/// Copy a directory tree, skipping ignored names and anything `skip` rejects.
pub fn copy_tree(from: &Path, to: &Path, skip: &dyn Fn(&Path) -> bool) -> Result<()> {
    for entry in walkdir::WalkDir::new(from)
        .into_iter()
        .filter_map(std::result::Result::ok)
    {
        let rel = entry.path().strip_prefix(from).unwrap();
        if rel.as_os_str().is_empty() || is_ignored_path(rel) || skip(rel) {
            continue;
        }
        let dest = to.join(rel);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&dest)?;
        } else if entry.file_type().is_file() {
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)?;
            }
            // Read and write rather than fs::copy: a copy can keep the source's old modified
            // time, and cargo would then think a just-replaced file hasn't changed.
            std::fs::read(entry.path())
                .and_then(|bytes| std::fs::write(&dest, bytes))
                .with_context(|| format!("copying {}", rel.display()))?;
        }
    }
    Ok(())
}

/// Create the workspace from the starter, with only the given stages' test files.
pub fn create(challenge: &Challenge, ws: &Path, unlocked: &[String]) -> Result<()> {
    std::fs::create_dir_all(ws)?;
    copy_tree(&challenge.starter_dir(), ws, &|rel| {
        challenge
            .stage_of_test_file(rel)
            .is_some_and(|s| !unlocked.contains(&s.id))
    })?;
    let gitignore = ws.join(".gitignore");
    if !gitignore.exists() {
        std::fs::write(&gitignore, "target/\n")?;
    }
    // A git repo lets the learner diff against the starter. Failure here is not fatal.
    let _ = git(ws, &["init", "-q", "-b", "main"]);
    let _ = git(ws, &["add", "-A"]);
    let _ = git(
        ws,
        &[
            "-c",
            "user.name=Feeling Rusty",
            "-c",
            "user.email=rusty@localhost",
            "commit",
            "-q",
            "-m",
            "Starter code",
        ],
    );
    Ok(())
}

/// Copy a newly unlocked stage's test files into the workspace (never overwrites): its own
/// `tests/<stage>.rs` and any other file its `test` checks name as their target.
pub fn unlock_stage(challenge: &Challenge, ws: &Path, stage: &str) -> Result<()> {
    let mut files = vec![stage];
    if let Some(s) = challenge.stage(stage) {
        files.extend(s.test_targets().filter(|t| *t != stage));
    }
    for file in files {
        let rel = Path::new("tests").join(format!("{file}.rs"));
        let from = challenge.starter_dir().join(&rel);
        let to = ws.join(&rel);
        if from.exists() && !to.exists() {
            std::fs::create_dir_all(to.parent().unwrap())?;
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

fn git(dir: &Path, args: &[&str]) -> Result<()> {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()?;
    if !status.success() {
        bail!("git {args:?} failed");
    }
    Ok(())
}

/// Resolve a path the browser sent us, refusing anything that escapes the workspace.
pub fn safe_join(ws: &Path, rel: &str) -> Result<PathBuf> {
    let rel_path = Path::new(rel);
    if rel.is_empty()
        || rel_path.is_absolute()
        || !rel_path
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
        || is_ignored_path(rel_path)
        || rel.chars().any(char::is_control)
    {
        bail!("invalid path");
    }
    Ok(ws.join(rel_path))
}

/// Why `create_new_file` couldn't make a file.
#[derive(Debug)]
pub enum CreateError {
    /// A file is already at the path.
    Exists,
    /// A folder is already at the path.
    IsFolder,
    /// Part of the path that has to be a folder is a file.
    ParentIsFile,
    /// The filesystem refuses the name, e.g. it's too long.
    BadName,
    Io(std::io::Error),
}

/// Create a file that mustn't exist yet, making any missing folders under `ws`.
/// Never overwrites, even a file that appeared a moment ago: the open is create-only.
pub fn create_new_file(ws: &Path, path: &Path, content: &str) -> Result<(), CreateError> {
    let attempt = || -> std::io::Result<()> {
        use std::io::Write;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?;
        file.write_all(content.as_bytes())
    };
    attempt().map_err(|e| {
        if path.is_dir() {
            CreateError::IsFolder
        } else if path
            .ancestors()
            .skip(1)
            .take_while(|a| a.starts_with(ws) && *a != ws)
            .any(Path::is_file)
        {
            CreateError::ParentIsFile
        } else if e.kind() == std::io::ErrorKind::AlreadyExists {
            CreateError::Exists
        } else if e.kind() == std::io::ErrorKind::InvalidFilename {
            CreateError::BadName
        } else {
            CreateError::Io(e)
        }
    })
}

/// Relative paths of the text files in the workspace, sorted, sources first.
pub fn list_files(ws: &Path) -> Vec<String> {
    let mut files: Vec<String> = crate::content::read_text_tree(ws)
        .into_iter()
        .map(|(path, _)| path)
        .filter(|p| p != ".gitignore")
        .collect();
    files.sort_by_key(|p| {
        let rank = if p.starts_with("src/") {
            0
        } else if p.starts_with("tests/") {
            1
        } else {
            2
        };
        (rank, p.clone())
    });
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_target_file_arrives_with_its_stage() {
        let dir = tempfile::tempdir().unwrap();
        let toml = "id = \"l8-x\"\ntitle = \"X\"\nlevel = 8\nkind = \"write\"\nsummary = \"s\"\nestimate_minutes = 5\n\n[[stage]]\nid = \"core\"\ntitle = \"Core\"\n\n[[stage]]\nid = \"stretch2\"\ntitle = \"Serde\"\nchecks = [{ kind = \"test\" }, { kind = \"test\", target = \"stretch2_serde\", features = [\"serde\"] }]\n";
        std::fs::write(dir.path().join("challenge.toml"), toml).unwrap();
        let tests = dir.path().join("starter/tests");
        std::fs::create_dir_all(&tests).unwrap();
        for f in ["core", "stretch2", "stretch2_serde"] {
            std::fs::write(tests.join(format!("{f}.rs")), "#[test]\nfn t() {}\n").unwrap();
        }
        std::fs::write(dir.path().join("starter/Cargo.toml"), "").unwrap();
        let content = crate::content::Content::load(dir.path()).unwrap();
        let challenge = content.get("l8-x").unwrap();
        let ws = dir.path().join("ws");
        create(challenge, &ws, &["core".into()]).unwrap();
        assert!(ws.join("tests/core.rs").exists());
        assert!(!ws.join("tests/stretch2_serde.rs").exists());
        unlock_stage(challenge, &ws, "stretch2").unwrap();
        assert!(ws.join("tests/stretch2.rs").exists());
        assert!(ws.join("tests/stretch2_serde.rs").exists());
    }

    #[test]
    fn a_test_file_the_learner_writes_is_never_copied_or_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let toml = "id = \"l8-x\"\ntitle = \"X\"\nlevel = 8\nkind = \"write\"\nsummary = \"s\"\nestimate_minutes = 5\n\n[[stage]]\nid = \"core\"\ntitle = \"Core\"\n\n[[stage]]\nid = \"stretch1\"\ntitle = \"Text\"\nchecks = [{ kind = \"test\" }, { kind = \"test\", target = \"card_text\" }]\n";
        std::fs::write(dir.path().join("challenge.toml"), toml).unwrap();
        let tests = dir.path().join("starter/tests");
        std::fs::create_dir_all(&tests).unwrap();
        for f in ["core", "stretch1"] {
            std::fs::write(tests.join(format!("{f}.rs")), "#[test]\nfn t() {}\n").unwrap();
        }
        std::fs::create_dir_all(dir.path().join("solution/tests")).unwrap();
        std::fs::write(
            dir.path().join("solution/tests/card_text.rs"),
            "#[test]\nfn answer() {}\n",
        )
        .unwrap();
        std::fs::write(dir.path().join("starter/Cargo.toml"), "").unwrap();
        let content = crate::content::Content::load(dir.path()).unwrap();
        let challenge = content.get("l8-x").unwrap();
        let ws = dir.path().join("ws");
        create(challenge, &ws, &["core".into()]).unwrap();
        unlock_stage(challenge, &ws, "stretch1").unwrap();
        assert!(ws.join("tests/stretch1.rs").exists());
        assert!(!ws.join("tests/card_text.rs").exists());
        let mine = "#[test]\nfn mine() {}\n";
        std::fs::write(ws.join("tests/card_text.rs"), mine).unwrap();
        unlock_stage(challenge, &ws, "stretch1").unwrap();
        assert_eq!(
            std::fs::read_to_string(ws.join("tests/card_text.rs")).unwrap(),
            mine
        );
    }

    #[test]
    fn create_new_file_makes_folders_and_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let ws = dir.path();
        let nested = ws.join("crates/geo/src/lib.rs");
        create_new_file(ws, &nested, "").unwrap();
        assert_eq!(std::fs::read_to_string(&nested).unwrap(), "");

        let existing = ws.join("tests/stamps.rs");
        std::fs::create_dir_all(existing.parent().unwrap()).unwrap();
        std::fs::write(&existing, "mine").unwrap();
        let err = create_new_file(ws, &existing, "").unwrap_err();
        assert!(matches!(err, CreateError::Exists), "{err:?}");
        assert_eq!(std::fs::read_to_string(&existing).unwrap(), "mine");
    }

    #[test]
    fn create_new_file_says_when_a_folder_is_in_the_way() {
        let dir = tempfile::tempdir().unwrap();
        let ws = dir.path();
        std::fs::create_dir_all(ws.join("tests")).unwrap();
        std::fs::create_dir_all(ws.join("src")).unwrap();
        std::fs::write(ws.join("src/lib.rs"), "mine").unwrap();
        let err = create_new_file(ws, &ws.join("tests"), "").unwrap_err();
        assert!(matches!(err, CreateError::IsFolder), "{err:?}");
        let err = create_new_file(ws, &ws.join("src/lib.rs/x.rs"), "").unwrap_err();
        assert!(matches!(err, CreateError::ParentIsFile), "{err:?}");
        assert_eq!(
            std::fs::read_to_string(ws.join("src/lib.rs")).unwrap(),
            "mine"
        );
        let long = "x".repeat(300) + ".rs";
        let err = create_new_file(ws, &ws.join(long), "").unwrap_err();
        assert!(matches!(err, CreateError::BadName), "{err:?}");
    }

    #[test]
    fn safe_join_rejects_escapes() {
        let ws = Path::new("/tmp/ws");
        assert!(safe_join(ws, "src/lib.rs").is_ok());
        assert!(safe_join(ws, "../x").is_err());
        assert!(safe_join(ws, "/etc/passwd").is_err());
        assert!(safe_join(ws, "src/../../x").is_err());
        assert!(safe_join(ws, ".git/config").is_err());
        assert!(safe_join(ws, "").is_err());
        // Any letter case: on a case-insensitive filesystem these are the same folders.
        assert!(safe_join(ws, ".GIT/x").is_err());
        assert!(safe_join(ws, ".Git/hooks/pre-commit").is_err());
        assert!(safe_join(ws, "TARGET/x").is_err());
        assert!(safe_join(ws, "cargo.lock").is_err());
        // Only whole components: a learner's own file with a similar name is fine.
        assert!(safe_join(ws, "src/Target.rs").is_ok());
        assert!(safe_join(ws, "tests/git.rs").is_ok());
        // Control characters, NUL included.
        assert!(safe_join(ws, "ctl\nname.rs").is_err());
        assert!(safe_join(ws, "nul\0.rs").is_err());
        assert!(safe_join(ws, "tab\t.rs").is_err());
    }
}
