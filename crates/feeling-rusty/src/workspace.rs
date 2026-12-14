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
        || rel_path
            .components()
            .any(|c| c.as_os_str().to_str().is_none_or(is_refused_component))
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

/// Characters HFS+ ignores inside a name, so `.g\u{200c}it` is `.git` there.
/// The same set git's `is_hfs_dotgit` skips.
fn hfs_ignores(c: char) -> bool {
    matches!(
        c,
        '\u{200c}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{206a}'..='\u{206f}' | '\u{feff}'
    )
}

/// A path component that a filesystem might treat as a reserved name, or rewrite
/// into another name. Judged on the whole component, so `Target.rs` is fine.
pub fn is_refused_component(name: &str) -> bool {
    // Windows drops a trailing dot or space, and `:` opens an alternate data stream.
    if name.ends_with(['.', ' ']) || name.contains(':') {
        return true;
    }
    if is_short_name_of_reserved(name) {
        return true;
    }
    let squashed: String = name.chars().filter(|&c| !hfs_ignores(c)).collect();
    let trimmed = squashed.trim_end_matches(['.', ' ']);
    // Unicode case folding, not just ASCII: KELVIN SIGN is k and LONG S is s to a
    // case-insensitive filesystem.
    is_ignored_component(&trimmed.to_uppercase().to_lowercase())
}

/// The 8.3 short names Windows can give the reserved names, derived the way git's
/// `is_ntfs_dot_generic` (path.c) derives them: the long name without its leading
/// dot, cut to six characters and ended at its last dot, then `~` and a number.
/// Each entry is that stem and the extension a short name keeps.
const SHORT_NAMES: [(&str, &str); 4] = [
    ("git", ""),
    ("target", ""),
    ("cargo", "loc"),
    ("ds_sto", ""),
];

/// `GIT~1`, `TARGET~2`, `CARGO~1.LOC`, `DS_STO~1`, or the hashed fallback NTFS
/// uses once those are taken: the stem's first two letters and four hex digits
/// (`GI7EBA~1`), which, as in git, may lose hex digits to a longer number as long
/// as stem, `~` and number fit in eight characters (`GI7EB~12`). Git hard-codes
/// each name's hash; we can't compute Windows' hash, so any hex digits count. Like git, anything after it but dots and spaces
/// makes it some other name: `notes~1.md` and `backup.rs.~2~` are fine.
fn is_short_name_of_reserved(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let lower = lower.trim_end_matches(['.', ' ']);
    let Some((stem, after)) = lower.split_once('~') else {
        return false;
    };
    let digits = after.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 || after.starts_with('0') {
        return false;
    }
    let rest = &after[digits..];
    SHORT_NAMES.iter().any(|(short, ext)| {
        let plain = stem == *short;
        let hashed = (2..=6).contains(&stem.len())
            && stem.len() + 1 + digits == 8
            && stem.starts_with(&short[..2])
            && stem[2..].bytes().all(|b| b.is_ascii_hexdigit());
        let tail = rest.is_empty() || (!ext.is_empty() && rest.strip_prefix('.') == Some(ext));
        (plain || hashed) && tail
    })
}

/// The same file or folder, however each was spelled or reached.
#[cfg(unix)]
fn same_file(a: &std::fs::Metadata, b: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    a.dev() == b.dev() && a.ino() == b.ino()
}

/// Refuse a path whose existing part (inside the workspace) is a link, or is the
/// workspace's `.git` or `target` under a spelling the name rules don't know.
/// A handful of `stat` calls: one per existing component, plus two.
pub fn check_on_disk(ws: &Path, path: &Path) -> Result<()> {
    let reserved = [".git", "target"].map(|n| ws.join(n));
    #[cfg(unix)]
    let reserved: Vec<std::fs::Metadata> = reserved
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok().filter(std::fs::Metadata::is_dir))
        .collect();
    #[cfg(not(unix))]
    let reserved: Vec<PathBuf> = reserved
        .iter()
        .filter(|p| p.is_dir())
        .filter_map(|p| std::fs::canonicalize(p).ok())
        .collect();
    for part in path.ancestors().take_while(|p| *p != ws) {
        let Ok(meta) = std::fs::symlink_metadata(part) else {
            continue; // not made yet
        };
        if meta.file_type().is_symlink() {
            bail!("invalid path: it goes through a link");
        }
        #[cfg(unix)]
        let aliased = reserved.iter().any(|r| same_file(r, &meta));
        #[cfg(not(unix))]
        let aliased = std::fs::canonicalize(part).is_ok_and(|c| reserved.contains(&c));
        if aliased {
            bail!("invalid path");
        }
    }
    Ok(())
}

/// `safe_join`, then `check_on_disk`: for every route that takes a path from the client.
pub fn resolve(ws: &Path, rel: &str) -> Result<PathBuf> {
    let path = safe_join(ws, rel)?;
    check_on_disk(ws, &path)?;
    Ok(path)
}

/// Relative paths of the text files in the workspace, sorted, sources first.
pub fn list_files(ws: &Path) -> Vec<String> {
    let mut files: Vec<String> = crate::content::read_text_tree(ws)
        .into_iter()
        .map(|(path, _)| path)
        .filter(|p| p != ".gitignore")
        // Never offer a file the file routes would refuse to open.
        .filter(|p| !p.split('/').any(is_refused_component))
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

    #[test]
    fn safe_join_refuses_filesystem_aliases_of_the_reserved_names() {
        let ws = Path::new("/tmp/ws");
        for rel in [
            // Windows drops a trailing dot or space.
            ".git.",
            ".git ",
            ".git. .",
            "target./x.rs",
            "src/lib.rs.",
            "src/lib.rs ",
            "Cargo.lock.",
            // NTFS short names, plain and hashed, of any name.
            "GIT~1",
            "git~1/hooks/pre-commit",
            "TARGET~1/x",
            "CARGO~1.LOC",
            "DS_STO~1",
            "GI7EBA~1",
            "git~12",
            "Target~3/x",
            "cargo~2.loc",
            "Ds_Sto~1",
            "gi1a2b~1/hooks/pre-commit",
            "TA9F3C~2/x",
            "CA00FF~1.LOC",
            "ds0abc~1",
            // Git's eight-character window: a shorter stem with a longer number.
            "gi7eb~12",
            "gi7e~123",
            "ta9f~123/x",
            "CA0~1234.LOC",
            "gi~12345",
            "git~1:stream",
            // Alternate data streams, and any other colon.
            ".git::$INDEX_ALLOCATION/hooks/pre-commit",
            ".git:stream",
            "target:x",
            "src/a:b.rs",
            // Characters HFS+ ignores inside a name.
            ".g\u{200c}it/hooks/pre-commit",
            "\u{200d}.git/config",
            ".git\u{200e}",
            ".gi\u{200f}t",
            "t\u{202a}arget/x",
            "targe\u{202e}t/x",
            ".git\u{206a}/x",
            ".git\u{206f}/x",
            "\u{feff}.git/x",
            ".git.\u{200c}/x",
            "Cargo\u{200c}.lock",
            // Case folding beyond ASCII: KELVIN SIGN folds to k, LONG S to s.
            "Cargo.loc\u{212a}",
            ".D\u{17f}_Store",
        ] {
            assert!(safe_join(ws, rel).is_err(), "{rel:?}");
        }
    }

    #[test]
    fn safe_join_keeps_names_that_only_look_like_reserved_ones() {
        let ws = Path::new("/tmp/ws");
        for rel in [
            "src/Target.rs",
            "src/targets.rs",
            "tests/git.rs",
            "my.git.notes.md",
            ".gitignore",
            ".github/workflows/ci.yml",
            ".gitkeep",
            "src/lib.rs~",
            "notes~.md",
            // A ~ and digits that aren't a short name of a reserved name.
            "notes~1.md",
            "backup.rs.~2~",
            "src/v~2.rs",
            "lib~1",
            "git~1x",
            "gizzzz~1",
            "cargo~1.rs",
            "target~1.rs",
            // Outside the window: more than eight characters, or not hex.
            "gi7eb~123",
            "gi7eb~1x",
            "gzzz~123",
            "src/naïve.rs",
            "docs/Ünïcödé.md",
            "crates/geo/src/lib.rs",
            "a.b.c/d.e",
        ] {
            assert!(safe_join(ws, rel).is_ok(), "{rel:?}");
        }
    }

    /// A workspace with a `.git` folder holding a hook, and a `src/lib.rs`.
    fn workspace() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".git/hooks")).unwrap();
        std::fs::create_dir_all(dir.path().join("target/debug")).unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/lib.rs"), "// mine\n").unwrap();
        dir
    }

    #[cfg(unix)]
    #[test]
    fn resolve_refuses_a_path_through_a_link() {
        let dir = workspace();
        let ws = dir.path();
        let outside = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(ws.join(".git"), ws.join("link")).unwrap();
        std::os::unix::fs::symlink(ws.join("target"), ws.join("out")).unwrap();
        std::os::unix::fs::symlink(outside.path(), ws.join("away")).unwrap();
        std::os::unix::fs::symlink(ws.join(".git/config"), ws.join("cfg.rs")).unwrap();
        std::os::unix::fs::symlink(outside.path().join("new"), ws.join("dangling.rs")).unwrap();
        // The name rules know none of these: only the filesystem check catches them.
        for rel in [
            "link/hooks/pre-commit",
            "link",
            "out/debug/x",
            "away/x.rs",
            "cfg.rs",
            "dangling.rs",
        ] {
            assert!(
                safe_join(ws, rel).is_ok(),
                "{rel:?} should pass the name rules"
            );
            assert!(resolve(ws, rel).is_err(), "{rel:?}");
        }
    }

    #[test]
    fn resolve_refuses_another_spelling_of_git_on_a_case_insensitive_filesystem() {
        let dir = workspace();
        let ws = dir.path();
        if !ws.join(".GIT").exists() {
            eprintln!("skipped: this filesystem is case-sensitive");
            return;
        }
        // Past the name rules (which already refuse .GIT), straight to the disk check.
        assert!(check_on_disk(ws, &ws.join(".GIT/hooks/pre-commit")).is_err());
        assert!(check_on_disk(ws, &ws.join(".Git")).is_err());
        assert!(check_on_disk(ws, &ws.join("TARGET/debug/x")).is_err());
    }

    #[test]
    fn resolve_accepts_ordinary_paths_new_and_existing() {
        let dir = workspace();
        let ws = dir.path();
        for rel in [
            "src/lib.rs",
            "src/new.rs",
            "tests/stamps.rs",
            "crates/geo/src/lib.rs",
            "src/Target.rs",
        ] {
            assert!(resolve(ws, rel).is_ok(), "{rel:?}");
        }
        // A workspace with no .git or target yet.
        let bare = tempfile::tempdir().unwrap();
        assert!(resolve(bare.path(), "src/lib.rs").is_ok());
    }

    #[test]
    fn refused_components_are_judged_as_whole_names() {
        for name in [
            "target",
            "TARGET",
            ".git",
            "Cargo.lock",
            ".DS_Store",
            ".git.",
            "GIT~1",
            "a:b",
        ] {
            assert!(is_refused_component(name), "{name:?}");
        }
        for name in ["Target.rs", "git.rs", "my.git.notes.md", "lib.rs~", "x"] {
            assert!(!is_refused_component(name), "{name:?}");
        }
    }

    #[test]
    fn the_file_list_leaves_out_names_the_file_routes_refuse() {
        let dir = workspace();
        let ws = dir.path();
        for name in [
            "notes~1.md",
            "backup.rs.~2~",
            "a:b.rs",
            "trailing.rs.",
            "space.rs ",
            "GIT~1",
        ] {
            std::fs::write(ws.join(name), "x\n").unwrap();
        }
        let files = list_files(ws);
        for name in ["notes~1.md", "backup.rs.~2~", "src/lib.rs"] {
            assert!(
                files.contains(&name.to_string()),
                "{name:?} missing from {files:?}"
            );
            assert!(resolve(ws, name).is_ok(), "{name:?}");
        }
        for name in ["a:b.rs", "trailing.rs.", "space.rs ", "GIT~1"] {
            assert!(
                !files.contains(&name.to_string()),
                "{name:?} listed in {files:?}"
            );
        }
    }
}
