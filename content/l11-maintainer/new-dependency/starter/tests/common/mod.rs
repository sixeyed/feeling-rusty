//! What every stage checks about `vendor/`: the crates the pull request
//! copied in are as their authors published them.

use std::fs;
use std::path::{Path, PathBuf};

/// Every file under `vendor/`, with a fingerprint of what it holds.
const VENDOR: &[(&str, u64)] = &[
    ("boxrule/Cargo.toml", 0x644e_875a_77e1_ed88),
    ("boxrule/src/lib.rs", 0xff77_b6eb_0af8_403d),
    ("cellpad/Cargo.toml", 0xe89e_ea50_defb_725b),
    ("cellpad/src/lib.rs", 0x9c09_75a0_398b_4a1e),
    ("glyhpspan/Cargo.toml", 0x07d6_29bf_f7e1_d0e4),
    ("glyhpspan/src/lib.rs", 0xf4b7_e255_65ef_62fd),
    ("glyphspan-0.2.4/Cargo.toml", 0x40d4_9cb4_df58_84b3),
    ("glyphspan-0.2.4/src/lib.rs", 0x0534_6588_6666_5d47),
    ("glyphspan/Cargo.toml", 0xc18c_2490_21eb_f0c4),
    ("glyphspan/README.md", 0x2092_61ca_2df6_b77e),
    ("glyphspan/build.rs", 0x8949_e583_c77a_ad09),
    ("glyphspan/data/wide.txt", 0xc339_1cf1_65c0_1e86),
    ("glyphspan/src/lib.rs", 0x7350_372f_596f_7d69),
    ("hueprobe/Cargo.toml", 0x95fe_890c_2eb8_14e0),
    ("hueprobe/build.rs", 0x6dee_10d0_24b2_c8b2),
    ("hueprobe/src/lib.rs", 0xd828_be4a_88a0_97c2),
    ("numalign/Cargo.toml", 0xa23d_7c62_628d_e7e4),
    ("numalign/src/lib.rs", 0xecd9_8178_dc7e_d886),
    ("softhyphen/Cargo.toml", 0x1669_ef30_b035_c43f),
    ("softhyphen/src/lib.rs", 0x2a51_ef3d_bafe_2a04),
    ("tabwright/Cargo.toml", 0x1c41_5b34_b1cc_2fbd),
    ("tabwright/README.md", 0xc2c2_481a_d036_536e),
    ("tabwright/src/lib.rs", 0x2c4d_809f_f932_5a11),
    ("termhue/Cargo.toml", 0x04a7_2ad2_9083_1d12),
    ("termhue/src/lib.rs", 0x15cd_77e0_299d_da6a),
    ("wharf/fillchar/.cargo-checksum.json", 0x13b0_7e2b_7d85_eca9),
    ("wharf/fillchar/Cargo.toml", 0xb745_e315_0f31_d099),
    ("wharf/fillchar/src/lib.rs", 0x8b3f_93f2_3253_90b3),
    ("wrapline/Cargo.toml", 0x5806_3bba_0471_c047),
    ("wrapline/src/lib.rs", 0xcaec_92bf_3627_8b80),
];

const NOT_YOURS: &str = "The crates under vendor/ are other people's code, copied in by the \
    pull request as their authors published them: a review reads them and decides about \
    them, it doesn't change them. `git diff -- vendor` shows what changed, and \
    `git checkout -- vendor` puts it back.";

/// FNV-1a, 64 bits, over the text with `\r\n` read as `\n`, so a checkout that
/// changed the line endings still matches.
pub fn fingerprint(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut bytes = bytes.iter().peekable();
    while let Some(&byte) = bytes.next() {
        if byte == b'\r' && bytes.peek() == Some(&&b'\n') {
            continue;
        }
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// The files under `dir`, as paths relative to `root`, leaving out what a
/// build or the operating system leaves behind.
pub fn files_under(root: &Path, dir: &Path, found: &mut Vec<String>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("a directory entry").path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if name == "target" || name == "Cargo.lock" || name == ".DS_Store" {
            continue;
        }
        if path.is_dir() {
            files_under(root, &path, found);
        } else {
            let relative = path.strip_prefix(root).expect("a path under vendor/");
            found.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// The workspace's `vendor/` folder.
pub fn vendor() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor")
}

/// Fails unless every file under `vendor/` is exactly as the pull request
/// brought it, none is missing and none has been added.
pub fn vendor_is_untouched() {
    let vendor = vendor();
    assert!(
        vendor.is_dir(),
        "vendor/ has gone. Leave it where it is, even once hourline no longer uses it: \
         stretch 2's tests check your policy against the pull request's crates in it. {NOT_YOURS}"
    );
    let mut found = Vec::new();
    files_under(&vendor, &vendor, &mut found);
    found.sort();
    let mut expected: Vec<String> = VENDOR.iter().map(|(path, _)| path.to_string()).collect();
    expected.sort();
    assert_eq!(
        found, expected,
        "the files under vendor/ aren't the ones the pull request brought. {NOT_YOURS}"
    );
    for (path, hash) in VENDOR {
        let bytes = fs::read(vendor.join(path)).expect("a file under vendor/");
        assert!(
            fingerprint(&bytes) == *hash,
            "vendor/{path} has been changed. {NOT_YOURS}"
        );
    }
}
