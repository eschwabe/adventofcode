# Advent Of Code

Solutions to puzzles at [adventofcode.com](https://adventofcode.com/), spanning multiple years and languages.

## Structure

```
adventofcode/
├── 2015/   # Rust solutions (one file per day)
├── 2016/   # C++ solutions (one file per day)
├── 2017/   # C# solutions (one file per day)
├── 2018/   # Python solutions
├── 2019/   # Kotlin solutions (one file per day)
├── 2021/   # Go solutions
├── 2024/   # TypeScript solutions (one file per day)
├── 2025/   # TypeScript solutions (one file per day)
├── 2026/   # Rust solutions (one file per day)
└── README.md
```

## Year-by-Year Breakdown

### 2015 — Rust
- Same layout and runner as 2026, with `day01.rs` through `day25.rs`
- Conventions are documented in [AGENTS.md](2015/AGENTS.md)

### 2016 — C++
- One CMake project, C++20 and its standard library only, with a file per day in `src/days/` (`day01.cpp` through `day25.cpp`)
- The assembunny computer for days 12, 23 and 25 is in `assembunny.cpp`, and the MD5 hash for days 5, 14 and 17 is in `md5.cpp`
- Conventions are documented in [AGENTS.md](2016/AGENTS.md)

### 2017 — C#
- One .NET solution, standard library only, with a file per day in `src/Days/` (`Day01.cs` through `Day25.cs`)
- The knot hash (days 10 and 14) and the instruction processor (days 18 and 23) are shared in `KnotHash.cs` and `Processor.cs`
- Conventions are documented in [AGENTS.md](2017/AGENTS.md)

### 2018 — Python
- One folder per day (`day1`, `day2`, `day3`)
- Each folder contains a standalone `.py` script for that day's puzzle

### 2019 — Kotlin
- One Gradle project, standard library only, with a file per day in `src/main/kotlin/advent/days/` (`Day01.kt` through `Day25.kt`)
- The Intcode computer that about half the days build on is in `Intcode.kt`
- Conventions are documented in [AGENTS.md](2019/AGENTS.md)

### 2021 — Go
- One folder per day (`day1` through `day10`)
- Each folder contains a `.go` file with the solution. It reads puzzle input from standard input

### 2024 — TypeScript
- One file per day in `src/days/` (`day01.ts` through `day16.ts`, `day24.ts` and `day25.ts`), run by `advent.ts`
- Puzzle inputs stored in `inputs/` (e.g. `1.txt`)
- Standard Node.js project (`package.json`, `tsconfig.json`)

### 2025 — TypeScript
- Same layout as 2024, with `day01.ts` through `day12.ts`
- Follows a documented convention in [AGENTS.md](2025/AGENTS.md):
  - Per-day functions: `day_N_parser`, `day_N_1`, `day_N_2`
  - Run via `npx ts-node advent.ts <day> <part> [input_file]`
  - Inputs in `inputs/N.txt`, examples in `examples/N-test.txt`
  - A switch statement at the bottom of `advent.ts` routes to the correct day/part

### 2026 — Rust
- One Cargo project, standard library only, with a file per day in `src/days/` (`day01.rs` through `day12.rs`)
- Conventions are documented in [AGENTS.md](2026/AGENTS.md):
  - Each day exposes `part1` and `part2`, with tests for the puzzle's examples in the same file
  - A `verify` command runs every day and compares the results with the accepted answers
- Puzzle inputs and answers are not committed, because Advent of Code [asks people not to share them](https://adventofcode.com/2026/about#faq_copying)

## Running Solutions

**C++ (2016):**

Needs CMake 3.25 or later and a compiler with C++20 support, such as GCC 13 or Clang 18.

```bash
cd 2016
cmake -B build && cmake --build build --parallel
build/advent <day> <part> [input_file]      # defaults to inputs/<day>.txt
ctest --test-dir build --output-on-failure  # puzzle examples
build/advent verify                         # all days against accepted answers
```

**C# (2017):**

The .NET version is pinned in `mise.toml`. With [mise](https://mise.jdx.dev/), run `mise trust && mise install` in the folder once.

```bash
cd 2017
dotnet run -c Release --project src -- <day> <part> [input_file]   # defaults to inputs/<day>.txt
dotnet test -c Release                                             # puzzle examples
dotnet run -c Release --project src -- verify                      # all days against accepted answers
```

**Python (2018):**
```bash
cd 2018/day1 && python3 day1.py   # reads your own day1-input.txt from the same folder
```

**Kotlin (2019):**

The Java and Gradle versions are pinned in `mise.toml`. With [mise](https://mise.jdx.dev/), run `mise trust && mise install` in the folder once.

```bash
cd 2019
gradle -q run --args="<day> <part> [input_file]"   # defaults to inputs/<day>.txt
gradle check                                       # puzzle examples and formatting
gradle -q run --args="verify"                      # all days against accepted answers
```

**Go (2021):**
```bash
cd 2021 && go run ./day1 < inputs/1.txt   # your own puzzle input
```

**TypeScript (2024, 2025):**
```bash
cd 2024 && npm install && npx ts-node advent.ts <input_file> <day>.<part>
cd 2025 && npm install && npx ts-node advent.ts <day> <part> [input_file]
```

**Rust (2015, 2026):**

The Rust version is pinned in each year's `mise.toml`. With [mise](https://mise.jdx.dev/), run `mise trust && mise install` in that year's folder once. Any other Rust install of that version or later should work too. If `cargo` isn't on your PATH, prefix commands with `mise exec --`.

```bash
cd 2026   # or 2015
cargo run --release -- <day> <part> [input_file]   # defaults to inputs/<day>.txt
cargo test --release                               # puzzle examples
cargo run --release -- verify                      # all days against accepted answers
```

`cargo run` needs your own puzzle input saved as `inputs/<day>.txt` in that year's folder. `verify` also needs accepted answers in `inputs/<day>-answers.txt`, one per line.

## Development Workflow (2024/2025 pattern)

1. Fetch the puzzle description for the given day
2. Save the puzzle input to `inputs/N.txt`
3. Implement a parser function to convert raw input into a usable data structure
4. Implement and test Part 1
5. Submit the Part 1 answer to unlock Part 2
6. Implement and test Part 2
7. Commit with a descriptive message (e.g. `Add Day N Part X solution - brief description`)

## Development Workflow (2015, 2026)

1. Save the puzzle input to `inputs/N.txt` (never committed here) and the example to `examples/N-test.txt`
2. Write a test for the example in `src/days/dayNN.rs`, then implement Part 1
3. Submit the Part 1 answer to unlock Part 2, and repeat
4. Record accepted answers in `inputs/N-answers.txt` and run `cargo run --release -- verify`
5. Check `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`
6. Commit only the code, with a message like `Add Day N Part X solution - brief description`

## CI

Pull requests run each year's tests and lint checks. The commands are in [AGENTS.md](AGENTS.md#checks).

| Language | Lint and format |
| --- | --- |
| Rust | `clippy`, `cargo fmt` |
| C++ | clang-format, clang-tidy |
| C# | `dotnet format`, compiler warnings as errors |
| Kotlin | ktlint |
| TypeScript | `tsc`, ESLint |
| Go | `golangci-lint` (includes `gofmt` and `go vet`) |
| Python | Ruff |

The tests check each day against the examples in its puzzle description, which are in each year's `examples/` folder.

## License

[MIT](LICENSE) for the solutions. Puzzle text and inputs belong to Advent of Code and are not included.
