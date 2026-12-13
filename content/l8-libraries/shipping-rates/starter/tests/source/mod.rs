//! Helpers that read the library's source as text, for what no compiler
//! check can see from here: the attributes on an item, the examples in its
//! docs, and which module a trait is declared in. They read code, not
//! prose, so a doc comment that mentions an attribute doesn't count.

#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

/// One file under `src/`: its path from `src/`, such as `carrier.rs`, and
/// its text.
pub struct SourceFile {
    pub path: String,
    pub text: String,
}

/// Every `.rs` file under `src/`, sorted by path.
pub fn library_files() -> Vec<SourceFile> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut paths = Vec::new();
    collect_rust_files(&src, &mut paths);
    paths.sort();
    paths
        .into_iter()
        .map(|path| SourceFile {
            text: fs::read_to_string(&path).expect("can read a file in src/"),
            path: path
                .strip_prefix(&src)
                .expect("a path under src/")
                .to_string_lossy()
                .replace('\\', "/"),
        })
        .collect()
}

fn collect_rust_files(dir: &Path, paths: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("can list src/").flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rust_files(&path, paths);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            paths.push(path);
        }
    }
}

/// A file in the crate's folder, such as `RELEASE.txt`, or `None` if it
/// isn't there.
pub fn crate_file(name: &str) -> Option<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).ok()
}

/// Rust source with its comments, doc comments included, taken out, and
/// every run of whitespace made one space. String literals are kept.
pub fn code(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0;
            while i < chars.len() {
                if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            out.push(' ');
        } else if c == '"' {
            out.push(c);
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                if chars[i] == '\\' {
                    out.push(chars[i]);
                    i += 1;
                }
                if let Some(&ch) = chars.get(i) {
                    out.push(ch);
                }
                i += 1;
            }
            out.push('"');
            i += 1;
        } else if c == '\'' && next.is_some() && chars.get(i + 2) == Some(&'\'') {
            // A character literal such as '"', which mustn't start a string.
            out.extend(&chars[i..i + 3]);
            i += 3;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The code of every file under `src/`, one after another.
pub fn library_code() -> String {
    library_files()
        .iter()
        .map(|file| code(&file.text))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The attributes written on the item that starts with `item`, such as
/// `pub struct QuoteOptions`, with spaces taken out: `#[non_exhaustive]`,
/// `#[derive(Debug,Clone)]`. Empty if there's no such item.
pub fn attributes_of(item: &str) -> Vec<String> {
    let code = library_code();
    let Some(start) = find_word(&code, item) else {
        return Vec::new();
    };
    let before: Vec<char> = code[..start].trim_end().chars().collect();
    let mut end = before.len();
    let mut attributes = Vec::new();
    while end > 0 && before[end - 1] == ']' {
        let mut depth = 0;
        let mut at = end;
        while at > 0 {
            at -= 1;
            match before[at] {
                ']' => depth += 1,
                '[' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
        }
        if at == 0 || before[at - 1] != '#' {
            break;
        }
        let attribute: String = before[at - 1..end]
            .iter()
            .filter(|c| !c.is_whitespace())
            .collect();
        attributes.push(attribute);
        end = at - 1;
        while end > 0 && before[end - 1] == ' ' {
            end -= 1;
        }
    }
    attributes
}

/// Where `word` starts in `text` as whole words, not as part of a longer
/// name.
pub fn find_word(text: &str, word: &str) -> Option<usize> {
    let is_name = |c: char| c.is_alphanumeric() || c == '_';
    let mut from = 0;
    while let Some(at) = text[from..].find(word).map(|i| i + from) {
        let starts = text[..at].chars().next_back().map_or(true, |c| !is_name(c));
        let ends = text[at + word.len()..]
            .chars()
            .next()
            .map_or(true, |c| !is_name(c));
        if starts && ends {
            return Some(at);
        }
        from = at + word.len();
    }
    None
}

/// A fenced code block in a doc comment.
pub struct Example {
    /// What follows the opening fence, such as `compile_fail` or
    /// `rust,no_run`, split at the commas.
    pub attributes: Vec<String>,
    /// The code, hidden `#` lines included, with its comments taken out
    /// and every run of whitespace made one space.
    pub code: String,
}

impl Example {
    pub fn is(&self, attribute: &str) -> bool {
        self.attributes.iter().any(|a| a == attribute)
    }

    /// Which of `names` the example uses without importing. A name counts
    /// as imported if a `use` anywhere in the example names it, or is a
    /// glob (`use l8_shipping_rates::*;`), or if the example writes it with
    /// a path, as in `l8_shipping_rates::Speed`. An example that uses a type
    /// it never imports fails to compile for that reason, not the one it's
    /// there to show.
    pub fn missing_imports<'a>(&self, names: &[&'a str]) -> Vec<&'a str> {
        let code = &self.code;
        let mut uses = Vec::new();
        let mut from = 0;
        while let Some(at) = find_word(&code[from..], "use").map(|i| i + from) {
            let end = code[at..].find(';').map_or(code.len(), |i| at + i);
            uses.push(&code[at..end]);
            from = end.max(at + 3);
        }
        let with_path = |name: &str| {
            code.match_indices(&format!("::{name}")).any(|(at, path)| {
                code[at + path.len()..]
                    .chars()
                    .next()
                    .map_or(true, |c| !(c.is_alphanumeric() || c == '_'))
            })
        };
        names
            .iter()
            .copied()
            .filter(|name| {
                find_word(code, name).is_some()
                    && !uses
                        .iter()
                        .any(|u| find_word(u, name).is_some() || u.trim_end().ends_with('*'))
                    && !with_path(name)
            })
            .collect()
    }
}

/// Every example in the doc comments, `///` and `//!`, under `src/`.
pub fn examples() -> Vec<Example> {
    let mut examples = Vec::new();
    for file in library_files() {
        let mut open: Option<(Vec<String>, Vec<String>)> = None;
        for line in file.text.lines() {
            let line = line.trim_start();
            let Some(doc) = line
                .strip_prefix("///")
                .or_else(|| line.strip_prefix("//!"))
            else {
                continue;
            };
            let doc = doc.trim();
            if let Some(fence) = doc.strip_prefix("```") {
                if let Some((attributes, lines)) = open.take() {
                    examples.push(Example {
                        attributes,
                        code: code(&lines.join("\n")),
                    });
                } else {
                    let attributes = fence
                        .split(',')
                        .map(|a| a.trim().to_string())
                        .filter(|a| !a.is_empty())
                        .collect();
                    open = Some((attributes, Vec::new()));
                }
            } else if let Some((_, lines)) = open.as_mut() {
                // rustdoc hides a line that is `#` alone or starts `# `.
                let shown = if doc == "#" {
                    ""
                } else {
                    doc.strip_prefix("# ").unwrap_or(doc)
                };
                lines.push(shown.to_string());
            }
        }
    }
    examples
}

/// Why the trait declared as `trait <name>` isn't sealed, or `None` if it
/// is: it has a supertrait that is `pub`, declared in a module that isn't
/// `pub`, and not brought out again by a `pub use`.
pub fn why_not_sealed(name: &str) -> Option<String> {
    let files = library_files();
    let code = library_code();
    let declaration = format!("trait {name}");
    let Some(at) = find_word(&code, &declaration) else {
        return Some(format!("no `trait {name}` found under src/"));
    };
    let header = &code[at + declaration.len()..];
    let header = &header[..header.find('{').unwrap_or(header.len())];
    let bounds = match (
        header.find("where Self:"),
        header.trim_start().strip_prefix(':'),
    ) {
        (Some(w), _) => &header[w + "where Self:".len()..],
        (None, Some(bounds)) => bounds,
        (None, None) => {
            return Some(format!(
                "`trait {name}` has no supertrait: nothing stops another crate implementing it"
            ))
        }
    };
    let mut reasons = Vec::new();
    for bound in bounds.split(['+', ',']) {
        let bound = bound.trim();
        let bound = bound.split('<').next().unwrap_or(bound);
        let Some(supertrait) = bound.rsplit("::").next().map(str::trim) else {
            continue;
        };
        if supertrait.is_empty() || supertrait.starts_with('\'') {
            continue;
        }
        reasons.push(sealing_problem(&files, supertrait)?);
    }
    Some(reasons.join("; "))
}

/// What stops `supertrait` sealing a trait, or `None` if it does.
///
/// The supertrait's path, from the crate down, is a list of modules: the
/// file it's in (`carrier.rs` is `carrier`), then any inline `mod` blocks
/// around it. Below the last module that isn't plain `pub`, everything is
/// `pub`, so a `pub use` that names the first thing below it, or a glob
/// `pub use` of that module, lets another crate name the supertrait.
fn sealing_problem(files: &[SourceFile], supertrait: &str) -> Option<String> {
    let all_code: Vec<String> = files.iter().map(|f| code(&f.text)).collect();
    for (file, code) in files.iter().zip(&all_code) {
        let declaration = format!("trait {supertrait}");
        let Some(at) = find_word(code, &declaration) else {
            continue;
        };
        if !code[..at].ends_with("pub ") {
            return Some(format!(
                "`{supertrait}` should be declared `pub trait {supertrait}`, in a module that isn't `pub`"
            ));
        }
        let mut chain: Vec<(String, bool)> = file_modules(&file.path)
            .into_iter()
            .map(|module| {
                let public = all_code
                    .iter()
                    .find_map(|code| {
                        let at = find_word(code, &format!("mod {module};"))?;
                        Some(code[..at].ends_with("pub "))
                    })
                    .unwrap_or(true);
                (module, public)
            })
            .collect();
        chain.extend(enclosing_modules(&code[..at]));
        let Some(last_private) = chain.iter().rposition(|(_, public)| !public) else {
            return Some(format!(
                "`{supertrait}` is in a module that's `pub` all the way up, so another crate can name it and implement it"
            ));
        };
        let exposed = chain
            .get(last_private + 1)
            .map_or(supertrait, |(name, _)| name.as_str());
        let private_module = chain[last_private].0.as_str();
        let reexported = all_code.iter().any(|code| {
            code.split(';').map(str::trim).any(|statement| {
                let Some(path) = statement
                    .find("pub use ")
                    .map(|at| &statement[at + "pub use ".len()..])
                else {
                    return false;
                };
                find_word(path, exposed).is_some()
                    || find_word(path, supertrait).is_some()
                    || path
                        .strip_suffix("::*")
                        .is_some_and(|module| module.rsplit("::").next() == Some(private_module))
            })
        });
        if reexported {
            return Some(format!(
                "a `pub use` brings out `{exposed}`, so another crate can name `{supertrait}` and implement it"
            ));
        }
        return None;
    }
    Some(format!("no `trait {supertrait}` found under src/"))
}

/// The inline `mod name { ... }` blocks still open at the end of `code`,
/// each with whether it's plain `pub`.
fn enclosing_modules(code: &str) -> Vec<(String, bool)> {
    let mut stack: Vec<Option<(String, bool)>> = Vec::new();
    let mut pending: Option<(String, bool)> = None;
    let words: Vec<&str> = code.split(' ').collect();
    for (i, word) in words.iter().enumerate() {
        if *word == "mod" {
            if let Some(name) = words.get(i + 1) {
                if !name.ends_with(';') {
                    let name = name.trim_end_matches('{').to_string();
                    let public = i > 0 && words[i - 1] == "pub";
                    pending = Some((name, public));
                }
            }
        }
        for c in word.chars() {
            match c {
                '{' => stack.push(pending.take()),
                '}' => {
                    stack.pop();
                }
                ';' => pending = None,
                _ => {}
            }
        }
    }
    stack.into_iter().flatten().collect()
}

/// The modules a file under `src/` is, from the crate down: `carrier.rs`
/// is `["carrier"]`, `lib.rs` is `[]`.
fn file_modules(path: &str) -> Vec<String> {
    let path = path.trim_end_matches(".rs");
    if path == "lib" {
        return Vec::new();
    }
    path.split('/')
        .filter(|part| *part != "mod")
        .map(str::to_string)
        .collect()
}
