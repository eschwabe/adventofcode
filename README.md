# Advent Of Code

Solutions to puzzles at [adventofcode.com](https://adventofcode.com), organized by year. Each year uses whichever language felt right at the time, so implementations and structure vary across folders.

## Structure

| Year | Language | Layout |
|------|----------|--------|
| [2018](2018) | Python | One folder per day (`day1/day1.py`, `day2/day2.py`, ...) |
| [2021](2021) | Go | One folder per day, each with its own solution and `input.txt` |
| [2024](2024) | TypeScript | Single `advent.ts` with all days, inputs in `inputs/` |
| [2025](2025) | TypeScript | Single `advent.ts` with all days, inputs in `inputs/` (see [2025/agent.md](2025/agent.md) for conventions) |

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

## Notes

- Puzzle input files are kept alongside their solutions in each year's folder.
- Each day typically implements a parser plus separate functions for Part 1 and Part 2.
