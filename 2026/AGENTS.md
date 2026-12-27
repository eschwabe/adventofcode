# Advent of Code 2026 - Agent Guide

Solutions are in Rust, standard library only. Ask before adding a crate.

## Structure

```
2026/
├── mise.toml         # pinned Rust version
├── examples/         # the puzzles' own examples
│   └── N-test.txt        (N-2-test.txt, N-3-test.txt for further ones)
├── inputs/           # never committed here
│   ├── N.txt             real input
│   ├── N-puzzle.md       puzzle text
│   └── N-answers.txt     accepted answers, one per line
└── src/
    ├── main.rs       # runner
    ├── lib.rs        # input_path() and example() helpers
    └── days/         # mod.rs (day table) and dayNN.rs (one file per day)
```

## Commands

Run from `2026/`. If `cargo` isn't on your PATH, prefix with `mise exec --`.

```bash
cargo run --release -- <day> <part> [input_file]   # defaults to inputs/<day>.txt
cargo run --release -- verify                      # every day against accepted answers
cargo test --release                               # puzzle examples
cargo fmt --check && cargo clippy --all-targets -- -D warnings
```

## Day files

- Start with a `//! Day N: Title` comment and a line or two on the key insight.
- Expose `pub fn part1(input: &str) -> Option<String>` and `part2`. `None` means not solved yet.
  Both are listed in `days/mod.rs`; a day with only one part to solve (day 12) lists just `part1`.
- Keep parsing separate from solving, and share work between the parts.
- Input arrives untrimmed: handle the trailing newline, and keep leading spaces if they matter.
- If the solution relies on something the puzzle doesn't guarantee, say so in a comment.

## Tests

Put tests in a `#[cfg(test)] mod tests` in the day file. Load examples with `crate::example`;
use only the puzzle's own examples, and never paste puzzle text or inputs into tracked files.

```rust
#[test]
fn part1_example() {
    let input = crate::example("1-test.txt");
    assert_eq!(part1(&input).as_deref(), Some("42"));
}
```

## Workflow

1. Save the input and puzzle text to `inputs/`, and the example to `examples/`.
2. Write the example test, then solve part 1.
3. Submit part 1 to unlock part 2, then repeat for part 2.
4. Record accepted answers in `inputs/N-answers.txt` and run `verify`.
5. Commit as `Add Day N Part X solution - brief description`.
