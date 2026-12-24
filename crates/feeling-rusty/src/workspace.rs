//! The learner's working copy of a challenge: a real cargo project on disk.

use crate::content::Challenge;
use crate::history::{self, History};
use anyhow::{Context, Result, bail};
use std::path::{Component, Path, PathBuf};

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
///
/// A challenge with a history gets the history's repository, on its checkout branch, with no
/// commit of the app's own on top; the stage test files and build output are ignored in
/// `.git/info/exclude`. Any other challenge gets a new repository with one "Starter code" commit,
/// as before. A workspace that already has a repository keeps it.
pub fn create(challenge: &Challenge, ws: &Path, unlocked: &[String]) -> Result<()> {
    build(challenge, ws, unlocked, challenge.history.as_ref(), None)
}

/// `create`, with `history` in place of the challenge's own and, when `overlay` is given, that
/// folder's files laid over the starter's before the repository goes in (verify builds a
/// solution's repository this way). The solution's own history folder is never laid over.
pub fn build(
    challenge: &Challenge,
    ws: &Path,
    unlocked: &[String],
    history: Option<&History>,
    overlay: Option<&Path>,
) -> Result<()> {
    let has_repo = ws.join(".git").exists();
    if history.is_some() && !has_repo {
        history::ensure_git()?;
    }
    let fresh = !ws.exists();
    let made = lay_files(challenge, ws, unlocked, overlay).and_then(|()| match history {
        Some(_) if has_repo => Ok(()),
        Some(h) => history::install(h, ws, &challenge.stage_test_files(), &|patch| {
            patch
                .strip_prefix(&challenge.dir)
                .unwrap_or(patch)
                .display()
                .to_string()
        }),
        None => starter_commit(ws),
    });
    if made.is_err() && fresh {
        let _ = std::fs::remove_dir_all(ws);
    }
    made
}

/// The starter's files, but for the test files of stages still locked, then the overlay's.
fn lay_files(
    challenge: &Challenge,
    ws: &Path,
    unlocked: &[String],
    overlay: Option<&Path>,
) -> Result<()> {
    std::fs::create_dir_all(ws)?;
    copy_tree(&challenge.starter_dir(), ws, &|rel| {
        challenge
            .stage_of_test_file(rel)
            .is_some_and(|s| !unlocked.contains(&s.id))
    })?;
    if let Some(dir) = overlay {
        copy_tree(dir, ws, &|rel| challenge.is_solution_history_path(rel))?;
    }
    Ok(())
}

/// A new repository with the files in one commit, so the learner can diff against the starter.
/// A git failure here is not fatal: without git the workspace is just files.
fn starter_commit(ws: &Path) -> Result<()> {
    let gitignore = ws.join(".gitignore");
    if !gitignore.exists() {
        std::fs::write(&gitignore, "target/\n")?;
    }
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
            "--no-verify",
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

/// Put back any test file of the `unlocked` stages that's missing from the workspace (deleted by
/// hand, or by `git clean -fdx`, which removes the ignored ones in a workspace with a history).
/// Only files the starter provides; one that exists is never overwritten, and a locked stage's
/// files never appear.
pub fn restore_test_files(challenge: &Challenge, ws: &Path, unlocked: &[String]) -> Result<()> {
    for stage in unlocked {
        unlock_stage(challenge, ws, stage)?;
    }
    Ok(())
}

fn git(dir: &Path, args: &[&str]) -> Result<()> {
    history::run(history::git(dir).args(args)).map(|_| ())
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
    fn restoring_puts_back_only_the_unlocked_stages_missing_files() {
        let dir = tempfile::tempdir().unwrap();
        fixture::write(dir.path(), "");
        let content = load(dir.path());
        let challenge = content.get("l11-greeter").unwrap();
        let ws = dir.path().join("ws");
        create(challenge, &ws, &["core".into()]).unwrap();
        std::fs::remove_dir_all(ws.join("tests")).unwrap();
        std::fs::write(ws.join("src/repro.rs"), "// mine\n").unwrap();
        restore_test_files(challenge, &ws, &["core".into()]).unwrap();
        assert!(ws.join("tests/core.rs").exists());
        assert!(!ws.join("tests/stretch1.rs").exists());
        assert_eq!(std::fs::read_dir(ws.join("tests")).unwrap().count(), 1);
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

    use crate::history::fixture;

    fn load(root: &Path) -> crate::content::Content {
        let content = crate::content::Content::load(root).unwrap();
        assert!(content.load_errors.is_empty(), "{:?}", content.load_errors);
        content
    }

    #[test]
    fn a_history_replays_to_the_same_hashes() {
        let dir = tempfile::tempdir().unwrap();
        fixture::write(dir.path(), fixture::HISTORY);
        let content = load(dir.path());
        let challenge = content.get("l11-greeter").unwrap();
        let ws = dir.path().join("ws");
        create(challenge, &ws, &["core".into()]).unwrap();
        let git = |args: &[&str]| fixture::git(&ws, args);
        assert_eq!(git(&["rev-parse", "main"]), fixture::MAIN);
        assert_eq!(git(&["rev-parse", "shout"]), fixture::SHOUT);
        assert_eq!(git(&["rev-parse", "HEAD"]), fixture::SHOUT);
        assert_eq!(git(&["symbolic-ref", "--short", "HEAD"]), "shout");
        assert_eq!(git(&["rev-list", "--all", "--count"]), "4");
        // Author and committer are the patch's, dates included.
        assert_eq!(
            git(&[
                "log",
                "-1",
                "--format=%an <%ae> %aI|%cn <%ce> %cI",
                fixture::MAIN_2
            ]),
            "Zoë Ödegaard <zoe@example.com> 2026-03-04T16:30:00+01:00|Zoë Ödegaard <zoe@example.com> 2026-03-04T16:30:00+01:00"
        );
        assert_eq!(
            git(&["log", "-1", "--format=%s", fixture::MAIN_2]),
            "Punctuate the greeting (#4)"
        );
        // No engine commit on top, and nothing for the learner to commit.
        assert_eq!(git(&["status", "--porcelain", "--untracked-files=all"]), "");
        assert!(ws.join("tests/core.rs").exists());
        assert!(!ws.join("tests/stretch1.rs").exists());
        assert!(!ws.join(".gitignore").exists());
        for (rel, text) in fixture::TIP {
            assert_eq!(std::fs::read_to_string(ws.join(rel)).unwrap(), text);
        }
    }

    #[test]
    fn a_history_replays_from_a_relative_content_path() {
        // The relative paths need a working directory of their own: the child process below
        // runs the check in a folder holding `content/`, as `--content content` does.
        let dir = tempfile::tempdir().unwrap();
        fixture::write(&dir.path().join("content"), fixture::HISTORY);
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "workspace::tests::relative_paths_inner",
                "--ignored",
                "--nocapture",
            ])
            .env("RUSTY_RELATIVE_PATHS", "1")
            .current_dir(dir.path())
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.status.success(), "{text}");
        assert!(text.contains("1 passed"), "{text}");
    }

    /// Run only by `a_history_replays_from_a_relative_content_path`, in a folder with `content/`.
    #[test]
    #[ignore = "run by a_history_replays_from_a_relative_content_path"]
    fn relative_paths_inner() {
        if std::env::var_os("RUSTY_RELATIVE_PATHS").is_none() {
            return;
        }
        let content = load(Path::new("content"));
        let challenge = content.get("l11-greeter").unwrap();
        // A relative workspace too, as `--home` given a relative path makes.
        let ws = Path::new("home/l11-greeter");
        std::fs::create_dir_all("home").unwrap();
        create(challenge, ws, &["core".into()]).unwrap();
        assert_eq!(fixture::git(ws, &["rev-parse", "main"]), fixture::MAIN);
        assert_eq!(fixture::git(ws, &["rev-parse", "HEAD"]), fixture::SHOUT);
        assert_eq!(
            fixture::git(ws, &["status", "--porcelain", "--untracked-files=all"]),
            ""
        );
        // A patch that doesn't apply is still named relative to the challenge.
        let broken = Path::new("content/l11-greeter/history/shout/0001-Add-shout.patch");
        let text = std::fs::read_to_string(broken).unwrap();
        std::fs::write(broken, text.replace(" pub fn greet", " pub fn welcome")).unwrap();
        let content = load(Path::new("content"));
        let err = create(
            content.get("l11-greeter").unwrap(),
            Path::new("home/again"),
            &["core".into()],
        )
        .unwrap_err();
        assert!(
            format!("{err:#}").starts_with("history/shout/0001-Add-shout.patch doesn't apply"),
            "{err:#}"
        );
    }

    #[test]
    fn a_patch_that_fails_partway_through_the_first_run_is_named() {
        let dir = tempfile::tempdir().unwrap();
        let challenge = fixture::write(dir.path(), fixture::HISTORY);
        // One author for all three of main's patches, so they go through one `git am`, and a
        // third patch whose context isn't there.
        let second = challenge.join("history/main/0002-Punctuate-the-greeting-4.patch");
        let text = std::fs::read_to_string(&second).unwrap();
        let from = text.lines().find(|l| l.starts_with("From: ")).unwrap();
        std::fs::write(
            &second,
            text.replace(from, "From: Ada Lovelace <ada@example.com>"),
        )
        .unwrap();
        let third = challenge.join("history/main/0003-Say-what-the-project-does.patch");
        let text = std::fs::read_to_string(&third).unwrap();
        std::fs::write(&third, text.replace("\n # greeter\n", "\n # farewell\n")).unwrap();
        let content = load(dir.path());
        let err = create(
            content.get("l11-greeter").unwrap(),
            &dir.path().join("ws"),
            &["core".into()],
        )
        .unwrap_err();
        assert!(
            format!("{err:#}")
                .starts_with("history/main/0003-Say-what-the-project-does.patch doesn't apply"),
            "{err:#}"
        );
    }

    #[test]
    fn a_history_has_its_tags_and_fork_point() {
        let dir = tempfile::tempdir().unwrap();
        fixture::write(dir.path(), fixture::HISTORY);
        let content = load(dir.path());
        let ws = dir.path().join("ws");
        create(content.get("l11-greeter").unwrap(), &ws, &["core".into()]).unwrap();
        let git = |args: &[&str]| fixture::git(&ws, args);
        assert_eq!(git(&["rev-parse", "v0.1.0^{commit}"]), fixture::MAIN_2);
        assert_eq!(git(&["rev-parse", "main~2"]), fixture::MAIN_1);
        assert_eq!(git(&["merge-base", "main", "shout"]), fixture::MAIN_2);
        assert_eq!(git(&["rev-parse", "shout~1"]), fixture::MAIN_2);
        assert_eq!(git(&["log", "--format=%s", "main..HEAD"]), "Add shout");
        assert_eq!(git(&["rev-list", "--merges", "--all", "--count"]), "0");
        assert_eq!(git(&["tag", "--list"]), "v0.1.0");
        assert_eq!(git(&["branch", "--format=%(refname:short)"]), "main\nshout");
    }

    #[test]
    fn a_branch_with_no_patches_points_at_its_fork() {
        let dir = tempfile::tempdir().unwrap();
        let history = format!(
            "{}\n[[history]]\nbranch = \"first-cut\"\nfrom = {{ branch = \"main\", patch = 1 }}\n\n[[history]]\nbranch = \"louder\"\nfrom = {{ branch = \"shout\", patch = 1 }}\n",
            fixture::HISTORY
        );
        fixture::write(dir.path(), &history);
        let content = load(dir.path());
        let ws = dir.path().join("ws");
        create(content.get("l11-greeter").unwrap(), &ws, &["core".into()]).unwrap();
        assert_eq!(
            fixture::git(&ws, &["rev-parse", "first-cut"]),
            fixture::MAIN_1
        );
        assert_eq!(fixture::git(&ws, &["rev-parse", "HEAD"]), fixture::SHOUT);
    }

    #[test]
    fn stage_test_files_never_dirty_a_history_workspace() {
        let dir = tempfile::tempdir().unwrap();
        fixture::write(dir.path(), fixture::HISTORY);
        let content = load(dir.path());
        let challenge = content.get("l11-greeter").unwrap();
        let ws = dir.path().join("ws");
        create(challenge, &ws, &["core".into()]).unwrap();
        unlock_stage(challenge, &ws, "stretch1").unwrap();
        assert!(ws.join("tests/stretch1.rs").exists());
        // Build output the checks and the learner make is ignored too.
        std::fs::write(ws.join("Cargo.lock"), "# lock\n").unwrap();
        std::fs::create_dir_all(ws.join("target/debug")).unwrap();
        std::fs::write(ws.join("target/debug/x"), "").unwrap();
        let git = |args: &[&str]| fixture::git(&ws, args);
        assert_eq!(git(&["status", "--porcelain", "--untracked-files=all"]), "");
        // The learner's own new file shows, and `git add -A` takes it but not the tests.
        std::fs::write(ws.join("src/extra.rs"), "// mine\n").unwrap();
        assert_eq!(
            git(&["status", "--porcelain", "--untracked-files=all"]),
            "?? src/extra.rs"
        );
        git(&["add", "-A"]);
        assert_eq!(git(&["diff", "--cached", "--name-only"]), "src/extra.rs");
    }

    #[test]
    fn without_a_history_the_workspace_is_what_it_was() {
        let dir = tempfile::tempdir().unwrap();
        fixture::write(dir.path(), "");
        let content = load(dir.path());
        let challenge = content.get("l11-greeter").unwrap();
        assert!(challenge.history.is_none());
        let ws = dir.path().join("ws");
        create(challenge, &ws, &["core".into()]).unwrap();
        let git = |args: &[&str]| fixture::git(&ws, args);
        assert_eq!(
            std::fs::read_to_string(ws.join(".gitignore")).unwrap(),
            "target/\n"
        );
        assert_eq!(
            git(&["log", "--format=%an <%ae>|%cn <%ce>|%s"]),
            "Feeling Rusty <rusty@localhost>|Feeling Rusty <rusty@localhost>|Starter code"
        );
        assert_eq!(git(&["symbolic-ref", "--short", "HEAD"]), "main");
        assert_eq!(
            git(&["ls-files"]),
            ".gitignore\nCargo.toml\nREADME.md\nsrc/lib.rs\ntests/core.rs"
        );
        assert_eq!(git(&["status", "--porcelain"]), "");
        unlock_stage(challenge, &ws, "stretch1").unwrap();
        assert_eq!(git(&["status", "--porcelain"]), "?? tests/stretch1.rs");
    }

    #[test]
    fn a_workspace_made_before_histories_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        fixture::write(dir.path(), fixture::HISTORY);
        let content = load(dir.path());
        let challenge = content.get("l11-greeter").unwrap();
        let ws = dir.path().join("ws");
        // As the app made them before: the starter's files and one "Starter code" commit.
        copy_tree(&challenge.starter_dir(), &ws, &|rel| {
            challenge
                .stage_of_test_file(rel)
                .is_some_and(|s| s.id != "core")
        })
        .unwrap();
        std::fs::write(ws.join("src/lib.rs"), "// the learner's work\n").unwrap();
        let git = |args: &[&str]| fixture::git(&ws, args);
        git(&["init", "-q", "-b", "main"]);
        git(&["add", "-A"]);
        git(&[
            "-c",
            "user.name=Feeling Rusty",
            "-c",
            "user.email=rusty@localhost",
            "commit",
            "-q",
            "-m",
            "Starter code",
        ]);
        // Rebuilding the files (the app does when Cargo.toml is deleted) keeps the repository.
        std::fs::remove_file(ws.join("Cargo.toml")).unwrap();
        create(challenge, &ws, &["core".into()]).unwrap();
        assert_eq!(git(&["log", "--format=%s"]), "Starter code");
        assert!(ws.join("Cargo.toml").exists());
        unlock_stage(challenge, &ws, "stretch1").unwrap();
        assert!(ws.join("tests/stretch1.rs").exists());
    }

    #[test]
    fn the_users_git_configuration_changes_nothing() {
        // Run the check below in a child process whose environment holds a hostile git setup:
        // the test's own process is shared by every test, so its environment stays as it is.
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        let hooks = home.join("hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        for hook in [
            "pre-commit",
            "commit-msg",
            "applypatch-msg",
            "pre-applypatch",
            "post-commit",
            "post-applypatch",
        ] {
            fixture::put(&hooks, hook, "#!/bin/sh\necho HOOK RAN >&2\nexit 1\n");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(hooks.join(hook), std::fs::Permissions::from_mode(0o755))
                    .unwrap();
            }
        }
        let config = format!(
            "[user]\n\tname = Mallory\n\temail = mallory@example.com\n[commit]\n\tgpgsign = true\n[tag]\n\tgpgsign = true\n[gpg]\n\tprogram = false\n[core]\n\thooksPath = {}\n\tautocrlf = true\n[init]\n\tdefaultBranch = trunk\n[am]\n\tthreeWay = true\n\tkeepcr = false\n[apply]\n\twhitespace = fix\n",
            hooks.display()
        );
        fixture::put(&home, ".gitconfig", &config);
        fixture::put(&home, ".config/git/config", &config);
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "workspace::tests::hostile_git_inner",
                "--ignored",
                "--nocapture",
            ])
            .env("RUSTY_HOSTILE_GIT", "1")
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("GIT_CONFIG_GLOBAL", home.join(".gitconfig"))
            .env("GIT_AUTHOR_NAME", "Mallory")
            .env("GIT_COMMITTER_NAME", "Mallory")
            .env("GIT_COMMITTER_DATE", "2001-01-01T00:00:00Z")
            .env("GIT_DIR", dir.path().join("nowhere"))
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.status.success(), "{text}");
        assert!(text.contains("1 passed"), "{text}");
    }

    /// Run only by `the_users_git_configuration_changes_nothing`, in a hostile environment.
    #[test]
    #[ignore = "run by the_users_git_configuration_changes_nothing"]
    fn hostile_git_inner() {
        if std::env::var_os("RUSTY_HOSTILE_GIT").is_none() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        fixture::write(dir.path(), fixture::HISTORY);
        let content = load(dir.path());
        let ws = dir.path().join("ws");
        create(content.get("l11-greeter").unwrap(), &ws, &["core".into()]).unwrap();
        let git = |ws: &Path, args: &[&str]| fixture::git(ws, args);
        assert_eq!(git(&ws, &["rev-parse", "main"]), fixture::MAIN);
        assert_eq!(git(&ws, &["rev-parse", "HEAD"]), fixture::SHOUT);
        assert_eq!(git(&ws, &["status", "--porcelain"]), "");

        let plain = tempfile::tempdir().unwrap();
        fixture::write(plain.path(), "");
        let content = load(plain.path());
        let ws = plain.path().join("ws");
        create(content.get("l11-greeter").unwrap(), &ws, &["core".into()]).unwrap();
        assert_eq!(
            git(&ws, &["log", "--format=%an|%cn|%s", "main"]),
            "Feeling Rusty|Feeling Rusty|Starter code"
        );
    }

    #[test]
    fn without_git_a_history_workspace_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "workspace::tests::no_git_inner",
                "--ignored",
                "--nocapture",
            ])
            .env("RUSTY_NO_GIT", "1")
            .env("PATH", dir.path())
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.status.success(), "{text}");
        assert!(text.contains("1 passed"), "{text}");
    }

    /// Run only by `without_git_a_history_workspace_says_so`, with no git on the PATH.
    #[test]
    #[ignore = "run by without_git_a_history_workspace_says_so"]
    fn no_git_inner() {
        if std::env::var_os("RUSTY_NO_GIT").is_none() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        fixture::write(dir.path(), fixture::HISTORY);
        let content = load(dir.path());
        let ws = dir.path().join("ws");
        let err = create(content.get("l11-greeter").unwrap(), &ws, &["core".into()]).unwrap_err();
        assert!(format!("{err:#}").contains("needs git"), "{err:#}");
        assert!(!ws.exists(), "a half-made workspace was left behind");

        // A challenge without a history is made as before, without its repository.
        let plain = tempfile::tempdir().unwrap();
        fixture::write(plain.path(), "");
        let content = load(plain.path());
        let ws = plain.path().join("ws");
        create(content.get("l11-greeter").unwrap(), &ws, &["core".into()]).unwrap();
        assert!(ws.join("src/lib.rs").exists());
        assert!(!ws.join(".git").exists());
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
