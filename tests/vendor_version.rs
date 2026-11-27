//! The crate version carries the vendored libtexprintf version as build
//! metadata (`0.1.0+1.31`); it must match `vendor/libtexprintf/UPSTREAM`.

#[test]
fn crate_version_matches_vendored_libtexprintf() {
    let metadata =
        env!("CARGO_PKG_VERSION").split_once('+').map(|(_, m)| m).expect("build metadata in the crate version");
    let upstream = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/vendor/libtexprintf/UPSTREAM"))
        .expect("read vendor/libtexprintf/UPSTREAM");
    let tag = upstream.lines().find_map(|l| l.strip_prefix("tag:")).expect("`tag:` line in UPSTREAM").trim();
    assert_eq!(tag, format!("v{metadata}"));
}
