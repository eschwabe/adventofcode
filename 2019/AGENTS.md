# Advent of Code 2019 - Agent Guide

Solutions are in Kotlin, standard library only. Ask before adding a dependency.

## Structure

```
2019/
├── mise.toml         # pinned Java and Gradle versions
├── build.gradle.kts  # pinned Kotlin and ktlint versions
├── inputs/           # local only, never committed
│   ├── N.txt             real input
│   ├── N-test.txt        example (N-2-test.txt, N-3-test.txt for further ones)
│   └── N-answers.txt     accepted answers, one per line
└── src/
    ├── main/kotlin/advent/
    │   ├── Main.kt       # runner
    │   ├── Intcode.kt    # the computer used by days 2, 5, 7, 9 and every odd day from 11
    │   ├── Letters.kt    # reads the block capitals drawn by days 8 and 11
    │   ├── Point.kt      # grid positions and directions
    │   └── days/         # Days.kt (day table) and DayNN.kt (one file per day)
    └── test/kotlin/advent/
```

## Commands

Run from `2019/`. If `gradle` isn't on your PATH, prefix with `mise exec --`.

```bash
gradle -q run --args="<day> <part> [input_file]"   # defaults to inputs/<day>.txt
gradle -q run --args="verify"                      # every day against accepted answers
gradle check                                       # tests and formatting; missing examples are skipped
AOC_REQUIRE_INPUTS=1 gradle check                  # missing examples fail
gradle ktlintFormat                                # fix formatting
```

## Day files

- Each day is an `object DayNN` with a KDoc comment: `Day N: Title`, then a line or two on the key insight.
- Expose `part1(input: String)` and `part2`, returning a number or string. `null` means no answer was found.
  Both are listed in `days/Days.kt`; day 25 has only `part1`.
- Keep parsing separate from solving, and share work between the parts.
- Input arrives untrimmed: handle the trailing newline, and keep leading spaces if they matter.
- If the solution relies on something the puzzle doesn't guarantee, say so in a comment.

## Tests

Examples are checked in `ExamplesTest.kt` with `checkExample` and `checkLines`, which load them from
`inputs/`. Never paste puzzle text, examples or inputs into tracked files.
