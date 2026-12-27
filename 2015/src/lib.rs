//! Advent of Code 2015: shared helpers and one module per day.

pub mod days;

use std::path::PathBuf;

/// Path of a file in the local, gitignored `inputs/` directory.
pub fn input_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(name)
}

/// Load one of the puzzle's own examples from `examples/` for a test.
pub fn example(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}
