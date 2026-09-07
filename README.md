# Advent Of Code

Solutions to puzzles at [adventofcode.com](https://adventofcode.com/), spanning multiple years and languages.

## Structure

```
adventofcode/
├── 2018/   # Python solutions
├── 2021/   # Go solutions
├── 2024/   # TypeScript solutions (single-file)
├── 2025/   # TypeScript solutions (single-file)
└── README.md
```

## Year-by-Year Breakdown

### 2018 — Python
- One folder per day (`day1`, `day2`, `day3`)
- Each folder contains a standalone `.py` script for that day's puzzle

### 2021 — Go
- One folder per day (`day1` through `day10`)
- Each folder contains a `.go` file with the solution and an `input.txt` with puzzle input

### 2024 — TypeScript
- Consolidated into a single `advent.ts` file containing all daily solutions
- Puzzle inputs stored in `inputs/` (e.g. `1.txt`, `12-test.txt` for test cases)
- Standard Node.js project (`package.json`, `tsconfig.json`)

### 2025 — TypeScript
- Same consolidated pattern as 2024: single `advent.ts` file
- Follows a documented convention in [agent.md](2025/agent.md):
  - Per-day functions: `day_N_parser`, `day_N_1`, `day_N_2`
  - Run via `npx ts-node advent.ts <day> <part> [input_file]`
  - Inputs in `inputs/N.txt`, test variants as `inputs/N-test.txt`
  - A switch statement at the bottom of `advent.ts` routes to the correct day/part

## Running Solutions

**Python (2018):**
```bash
python3 2018/day1/day1.py
```

**Go (2021):**
```bash
cd 2021/day1 && go run day1.go
```

**TypeScript (2024, 2025):**
```bash
cd 2024 && npm install && npx ts-node advent.ts <day> <part> [input_file]
```

## Development Workflow (2024/2025 pattern)

1. Fetch the puzzle description for the given day
2. Save the puzzle input to `inputs/N.txt`
3. Implement a parser function to convert raw input into a usable data structure
4. Implement and test Part 1
5. Submit the Part 1 answer to unlock Part 2
6. Implement and test Part 2
7. Commit with a descriptive message (e.g. `Add Day N Part X solution - brief description`)