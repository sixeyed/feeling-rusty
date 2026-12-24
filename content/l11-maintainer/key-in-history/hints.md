<!-- stage: core -->
The files on `main` are where the key is now, and Tom's comment in the issue says it isn't there. Where else does a repository keep the text of every file it has ever had?

---

The pickaxe, `git log -S`, finds the commits where a piece of text comes or goes. Give it `--all`, so it looks beyond `main`, and search for what Tallowbook's message gives you: the prefix every key has, and the key's first group.

---

The oldest commit the pickaxe lists is the one that brought the key in: its subject gives the number, and `git show` on it gives the file. There's a later commit in the list too; look at what it did to that file, then ask whether the commit before it is any different for having a successor.

<!-- stage: stretch1 -->
A rewritten repository is a fresh copy of the history without the key. Think about who already has the old copy, and which single step makes their copy harmless whatever they do with it. That's your first answer. For the code, think about when `option_env!` reads its variable.

---

For the code, `Io` grows the `env` field the brief gives, and `ApiKey` can get a constructor that asks it for `TALLOWBOOK_KEY`. For the history, `git filter-branch --tree-filter` over `-- --all`, with `--tag-name-filter cat`, replaces the key in every commit's files; then the manual's three steps, in order, take away the backups, the reflogs and the loose objects.

---

In `commands.rs`'s `invoice`, the key lookup through `io.env` replaces `built_in_key`, and a missing or blank value becomes an error variant of its own in `error.rs` that names the variable. For the history, the place is the brief's filter-branch example: give it the key's full text in place of the password, and it finds both files that hold it. The approach is to prove each step rather than trust its output: `git log --all -S` with the key says whether any commit on any branch or tag still has it.

<!-- stage: stretch2 -->
Each of the three changes closes a different way a key gets out: a file someone commits by accident, a value someone prints while debugging, and a key pasted into the code. Which of them does the project have no protection against at all right now?

---

A `.gitignore` pattern with no `/` in it matches at any depth. `std::fmt::Debug` can be implemented by hand instead of derived. The scan needs `std::fs::read_dir` to walk the folders, and a comparison of the bytes after each `"TLWB-"` with the shape the brief gives.

---

`.gitignore` gets one new line. `ApiKey` loses `Debug` from its `derive` and gets an `impl fmt::Debug` in `invoice.rs` that writes the type's name and nothing of the key. `tests/no_keys.rs` collects the files under each package's `src/` and `tests/` and fails listing the lines that match; the pretend key in `tests/cli.rs` (two lines in `invoices_a_client_s_projects`) becomes something that isn't key-shaped.

<!-- stage: stretch3 -->
A rule a reviewer has to remember is a rule that gets missed, as #172 showed. Which of CONTRIBUTING.md's rules could the compiler and clippy enforce instead?

---

Cargo's `[workspace.lints]` table, with `[lints] workspace = true` in every package, sets the levels once for the whole workspace. Clippy reads `allow-unwrap-in-tests` and `allow-dbg-in-tests` from a `clippy.toml`.

---

The root `Cargo.toml` gets `[workspace.lints.rust]` and `[workspace.lints.clippy]` tables, and it and each crate's `Cargo.toml` a `[lints]` table; `clippy.toml` goes beside it. Clippy then points at `import_file` in `invoice.rs`, whose `writeln!` calls each `unwrap` a `fmt::Result` that can't fail when the target is a `String`, and at a `dbg!` in `commands.rs`'s `invoice`: build the file in a way that has no `Result` to unwrap, and take the `dbg!` out.
