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
| 2017 | C#, standard library only | `src/Days/DayNN.cs` | `2017/AGENTS.md` |
| 2016 | C++20, standard library only | `src/days/dayNN.cpp` | `2016/AGENTS.md` |

Read the year's own guide before changing it.

The 2024 runner differs from 2025. Run a day with `npx ts-node advent.ts inputs/1.txt 1.1` (input file, then day and part), and import new days in `advent.ts` and add them to `functionMap`.

## Checks

CI runs these on every pull request:

```bash
(cd 2026 && cargo test --release && cargo fmt --check && cargo clippy --all-targets -- -D warnings)   # also 2015
(cd 2019 && gradle check)
(cd 2016 && cmake -B build && cmake --build build --parallel && ctest --test-dir build)   # also clang-format and clang-tidy
(cd 2025 && npm ci && npm run typecheck && npm run lint && npm test)   # also 2024
(cd 2021 && golangci-lint run && go test ./...)
(cd 2017 && dotnet format --verify-no-changes && dotnet test -c Release)
(cd 2018 && ruff check && ruff format --check && python3 -m unittest)
```

A merge needs only the `All checks` job, which passes when every other job does. When you add a job to `ci.yml`, add it to the `needs` list of `all` too; otherwise its failures won't block a merge.

Tests check each day against the examples in its puzzle description. Use only those, never made-up ones.

Examples are in each year's `examples/` folder, as `N-test.txt`, then `N-2-test.txt` for a second one. A missing example fails its test.

The TypeScript years install two compilers. `tsc` is version 7 (`@typescript/native`), and the `typescript` package is version 6, because `typescript-eslint` still needs it.

## Rules

- Never commit puzzle text, inputs or answers, because Advent of Code [asks people not to share them](https://adventofcode.com/about#faq_copying). Inputs and answers go in a private repository. Examples from the puzzle descriptions can be committed. `.gitignore` covers the usual file names.
- `.gitignore` starts by ignoring everything and then allows files that have an extension, so a new file without one needs `git add -f` or its own exception.
- Commit messages look like `Add Day N Part X solution - brief description`.
- Changes to `master` go through a pull request.
