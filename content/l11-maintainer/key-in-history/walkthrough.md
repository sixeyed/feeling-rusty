<!-- stage: core -->
Tom deleted the key in #176, and `main` really doesn't have it: `grep` on the workspace finds nothing. But git never forgets a file. Every commit holds a complete snapshot of the project, and a commit that deletes a file adds a new snapshot without changing any of the old ones, so the key is still in every commit from the one that added it to the one before Tom's. Anyone who checks out `v0.5.0-beta.1`, or runs `git show` on an old commit, reads it.

The pickaxe is the way in:

```
$ git log --all --oneline -S TLWB-K7QM
bfd585f cli: Take the Tallowbook key out of the source (#176)
691a54e docs: Show hourline invoice in the README (#174)
bca34a9 cli: Add hourline invoice, for Tallowbook imports (#172)
$ git show bca34a9 -- crates/hourline-cli/src/config.rs
...
+/// TODO: read this from somewhere else before the release.
+pub const ACCOUNT_KEY: &str = "TLWB-K7QM-...";
```

`-S` counts occurrences, so it lists each commit where the count changes: #172 added the key in `config.rs`, #174 added it a second time, in the README's example output (Lena pasted what her terminal printed), and #176 took both out. That's the answer to all three questions: `crates/hourline-cli/src/config.rs`, `172`, and `no`.

Note the second copy. Real leaks are rarely in one place: the key gets pasted into a test, a README, an issue, a CI log. If you'd only looked at #172's change you'd have missed it, and stretch 1's rewrite would have left it behind. `git grep TLWB-K7QM $(git rev-list --all)` is the slower, thorough check: it searches every file of every commit, and lists both paths.

`-S` looks for exact text. `-G<regex>` looks for added or removed lines that match a regular expression, which is how you'd hunt for any key of a format rather than one key you know.

<!-- stage: stretch1 -->
**Revoke first.** The key has been public for two months. Rewriting removes it from this repository and nowhere else: clones, forks, CI caches and backups keep it, and you can't reach them. Revoking it makes every copy useless at once, so it comes before anything that takes time. Then a new key, where the code can find it; then the clean-up; then telling people.

**The code.** `option_env!` "optionally inspects an environment variable at compile time", as its documentation says, so a release built with `TALLOWBOOK_KEY` set carries the key inside the binary. Read it at run time instead:

```rust
impl ApiKey {
    pub fn from_env(env: &dyn Fn(&str) -> Option<String>) -> Option<ApiKey> {
        env(KEY_VARIABLE)
            .filter(|key| !key.trim().is_empty())
            .map(ApiKey::new)
    }
}

// in commands.rs's invoice
let key = ApiKey::from_env(io.env).ok_or(CliError::MissingKey)?;
```

**The history.** The tree filter replaces the key's text rather than deleting files, so every commit still builds. A commit the filter doesn't change keeps its hash, so the eight before #172 and `v0.4.0` are untouched. Without `-- --all`, `invoice-rounding` and `v0.5.0-beta.1` would keep the old commits. The backups, reflogs and loose objects are checked too: harmless once the key is revoked, but `git push --mirror` sends `refs/original/`, a copy of `.git` takes the objects, and checking is the only way to be sure nothing kept the key.

**What no check sees.** After `git push --force --all` and `--tags`, a hosting service still serves the old commits by their hashes, and through pull requests and forks, until its support team purges them; GitHub's guide to removing sensitive data says to ask its support. Everyone with a clone must clone again: a plain `git pull` would merge the old history back in.

**The tools a real project would use.** git's own warning points to `git filter-repo`, whose documentation describes `--replace-text <file>`, replacing each listed text everywhere in the history with `***REMOVED***` by default; the BFG Repo-Cleaner's documents a `--replace-text` too. Neither is installed here: that's their documentation, not something run.

**Rebasing** also passes, with more work: `edit` on #172 and #174, the key replaced at each stop, then two conflicts at #176, `CONFLICT (content): Merge conflict in README.md` and `CONFLICT (modify/delete): crates/hourline-cli/src/config.rs deleted in bfd585f ... and modified in HEAD.`, resolved by taking #176's README (`git checkout --theirs README.md`) and `git rm` on the file; then `git tag -f` and `git rebase --onto` for the tag and Hal's branch.

<!-- stage: stretch2 -->
CONTRIBUTING.md already said never to commit a secret, and it didn't stop #172. A rule only a person checks is a rule that gets missed on a busy day; each of these turns one into something a tool checks.

`.env` without a slash matches a file of that name in any folder, which is what gitignore's documentation says of a pattern with no separator in it:

```
# Keys and other secrets live in the environment, and some people keep
# them in a .env file: never commit one.
.env
```

A derived `Debug` prints every field, and `{:?}` turns up in log lines, error messages and `dbg!`. Writing it by hand keeps the key out of all of them, and anything that derives `Debug` around an `ApiKey` gets the redacted form too:

```rust
impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKey(<redacted>)")
    }
}
```

The scan is the part that would have caught #172, before review: `cargo test --workspace` runs it locally and in CI. The shape check is a handful of byte comparisons:

```rust
fn rest_is_key_shaped(text: &[u8]) -> bool {
    let shape = b"xxxx-xxxx-xxxx-xxxx-xxxx";
    text.len() >= shape.len()
        && shape.iter().zip(text).all(|(want, got)| match want {
            b'x' => got.is_ascii_uppercase() || got.is_ascii_digit(),
            _ => got == want,
        })
        && !text.get(shape.len()).is_some_and(|next| next.is_ascii_alphanumeric())
}
```

Its first catch is the project's own pretend key in `tests/cli.rs`. That's the right result: a scanner can't know which keys are pretend, so test data uses something that isn't shaped like a key, and the scan never needs an allow-list.

A test only runs where tests run. Real projects add scanners that look wider: a pre-commit hook running a tool such as gitleaks or TruffleHog, which know hundreds of providers' formats and can scan the whole history; the same tools as a CI job; and the hosting service's own scanning, such as GitHub's push protection, which refuses a push that holds a known provider's key. Those know real formats, which is why this challenge's key has a format no provider uses.

<!-- stage: stretch3 -->
`[workspace.lints]` puts the project's rules in one place, and `[lints] workspace = true` in each package applies them, so a new crate can't quietly skip them:

```toml
[lints]
workspace = true

[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
unwrap_used = "deny"
dbg_macro = "deny"
```

`forbid` for `unsafe_code`, because hourline has none and means to keep it that way: a `forbid` can't be undone by an `#[allow]` further in, where a `deny` can. The two clippy lints are in the `restriction` group, which clippy's documentation says isn't meant to be enabled as a whole; you pick the ones that are your policy. `clippy.toml` then excuses tests, where a panic is how a test fails:

```toml
allow-unwrap-in-tests = true
allow-dbg-in-tests = true
```

The lints find what review missed in #172. A `dbg!` in `invoice`, which printed the report options to standard error whenever a client had no time; delete it. And `import_file` unwraps every `writeln!`, because `fmt::Write` for a `String` returns a `Result` that is never an error. `.expect("...")` would satisfy the lint (`expect_used` is a separate one, not denied here), but building the lines with `format!` leaves nothing to unwrap:

```rust
let mut lines = vec![
    HEADER.to_string(),
    format!("key {}", key.as_str()),
    format!("client {client}"),
];
// ... the dates, a line per project, the total
lines.iter().map(|line| format!("{line}\n")).collect()
```

Silencing the lints with `#[allow(clippy::unwrap_used)]` on the function would pass clippy and fail the stage's tests, and CONTRIBUTING.md asks for the same. Static analysis in CI is this, done for every change: the lint job's `cargo clippy --workspace --all-targets -- -D warnings` now enforces the rules, and nobody has to remember them.
