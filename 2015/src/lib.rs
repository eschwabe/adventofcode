//! Advent of Code 2015: shared helpers and one module per day.

pub mod days;

use std::path::PathBuf;

/// Path of a file in the local, gitignored `inputs/` directory.
pub fn input_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(name)
}

/// Load an example for a test, or `None` (with a note) if it isn't on this machine.
///
/// Set `AOC_REQUIRE_INPUTS=1` to make a missing file fail the test instead.
/// Any error other than "not found" always fails.
pub fn example(name: &str) -> Option<String> {
    let path = input_path(name);
    match std::fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let required = std::env::var("AOC_REQUIRE_INPUTS").is_ok_and(|v| v == "1");
            assert!(!required, "missing required input {}", path.display());
            eprintln!("SKIPPED: {} not found", path.display());
            None
        }
        Err(e) => panic!("cannot read {}: {e}", path.display()),
    }
}
