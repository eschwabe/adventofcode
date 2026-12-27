# AGENTS.md

Guidance for coding agents working in this repository.

## Overview

[Advent of Code](https://adventofcode.com/) solutions, one folder per year. Each year is a separate project in its own language, and there is no shared code or build.

| Year | Language | Layout | Guide |
| --- | --- | --- | --- |
| 2015, 2026 | Rust, standard library only | `src/days/dayNN.rs` | `AGENTS.md` in each folder |
| 2025 | TypeScript | `src/days/dayNN.ts` | `2025/AGENTS.md` |
| 2024 | TypeScript | `src/days/dayNN.ts` | see below |
| 2021 | Go | `dayN/dayN.go` | none |
| 2019 | Kotlin, standard library only | `src/main/kotlin/advent/days/DayNN.kt` | `2019/AGENTS.md` |
| 2018 | Python 3 | `dayN/dayN.py` | none |

Read the year's own guide before changing it.

The 2024 runner differs from 2025. Run a day with `npx ts-node advent.ts inputs/1.txt 1.1` (input file, then day and part), and import new days in `advent.ts` and add them to `functionMap`.

## Checks

CI runs these on every pull request:

```bash
(cd 2026 && cargo test --release && cargo fmt --check && cargo clippy --all-targets -- -D warnings)   # also 2015
(cd 2019 && gradle check)
(cd 2025 && npm ci && npm run typecheck && npm run lint && npm test)   # also 2024
(cd 2021 && golangci-lint run && go test ./...)
(cd 2018 && ruff check && ruff format --check && python3 -m unittest)
```

Tests check each day against the examples in its puzzle description. Use only those, never made-up ones.

The examples can't be committed, so tests load them from the year's local `inputs/` folder (`N-test.txt`, then `N-2-test.txt` for a second one). A missing example is skipped, which is what happens to most tests in CI. Set `AOC_REQUIRE_INPUTS=1` to make it fail instead.

## Rules

- Never commit puzzle text, examples, inputs or answers. Advent of Code [asks people not to share them](https://adventofcode.com/about#faq_copying). `.gitignore` covers the usual file names.
- `.gitignore` starts by ignoring everything and then allows files that have an extension, so a new file without one needs `git add -f` or its own exception.
- Commit messages look like `Add Day N Part X solution - brief description`.
- Changes to `master` go through a pull request.
