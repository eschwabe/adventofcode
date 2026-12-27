# Advent of Code 2015 - Agent Guide

Solutions are in Rust, standard library only. Ask before adding a crate.

## Structure

```
2015/
├── mise.toml         # pinned Rust version
├── inputs/           # local only, never committed
│   ├── N.txt             real input
│   ├── N-test.txt        example (N-2-test.txt, N-3-test.txt for further ones)
│   ├── N-puzzle.md       puzzle text
│   └── N-answers.txt     accepted answers, one per line
├── tests/
│   └── made_up_examples.rs   # both parts of each day, always run
└── src/
    ├── main.rs       # runner
    ├── lib.rs        # input_path() and example() helpers
    └── days/         # mod.rs (day table) and dayNN.rs (one file per day)
```

## Commands

Run from `2015/`. If `cargo` isn't on your PATH, prefix with `mise exec --`.

```bash
cargo run --release -- <day> <part> [input_file]   # defaults to inputs/<day>.txt
cargo run --release -- verify                      # every day against accepted answers
cargo test --release                               # made-up examples, then the puzzles' own; missing files are skipped
AOC_REQUIRE_INPUTS=1 cargo test --release          # missing files fail
cargo fmt --check && cargo clippy --all-targets -- -D warnings
```

## Day files

- Start with a `//! Day N: Title` comment and a line or two on the key insight.
- Expose `pub fn part1(input: &str) -> Option<String>` and `part2`. `None` means not solved yet.
  Both are listed in `days/mod.rs`; a day with only one part to solve (day 25) lists just `part1`.
- Keep parsing separate from solving, and share work between the parts.
- Input arrives untrimmed: handle the trailing newline, and keep leading spaces if they matter.
- If the solution relies on something the puzzle doesn't guarantee, say so in a comment.

## Tests

Add a made-up example for each part to `tests/made_up_examples.rs`. CI has no puzzle files, so
these are its only check of most days. Invent the input, and get the answer by hand or from a
separate brute-force program, not from the solution being tested.

Put tests for the puzzle's own examples in a `#[cfg(test)] mod tests` in the day file. Load examples with `crate::example`;
never paste puzzle text, examples or inputs into tracked files.

```rust
#[test]
fn part1_example() {
    let Some(input) = crate::example("1-test.txt") else { return };
    assert_eq!(part1(&input).as_deref(), Some("42"));
}
```

## Workflow

1. Save the input, puzzle text and example to `inputs/`.
2. Write the example test, then solve part 1.
3. Submit part 1 to unlock part 2, then repeat for part 2.
4. Record accepted answers in `inputs/N-answers.txt` and run `verify`.
5. Commit as `Add Day N Part X solution - brief description`.
