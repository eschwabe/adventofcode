# Advent of Code 2017 - Agent Guide

Solutions are in C#, standard library only. Ask before adding a dependency.

## Structure

```
2017/
├── mise.toml               # pinned .NET version
├── global.json             # test runner used by dotnet test
├── Directory.Build.props   # settings for both projects; warnings are errors
├── examples/               # the puzzles' own examples
│   └── N-test.txt              (N-2-test.txt for a second one)
├── inputs/                 # never committed here
│   ├── N.txt                   real input
│   └── N-answers.txt           accepted answers, one per line
├── src/
│   ├── Program.cs          # runner
│   ├── Input.cs            # splits input into lines, words and numbers
│   ├── Point.cs            # grid positions and directions
│   ├── KnotHash.cs         # the hash used by days 10 and 14
│   ├── Processor.cs        # the machine used by days 18 and 23
│   └── Days/               # DayTable.cs (day table) and DayNN.cs (one file per day)
└── tests/
```

## Commands

Run from `2017/`. If `dotnet` isn't on your PATH, prefix with `mise exec --`.

```bash
dotnet run -c Release --project src -- <day> <part> [input_file]   # defaults to inputs/<day>.txt
dotnet run -c Release --project src -- verify                      # every day against accepted answers
dotnet test -c Release                                             # puzzle examples
dotnet format                                                      # fix formatting
```

## Day files

- Each day is a `static class DayNN` with a summary comment: `Day N: Title`, then a line or two on the key insight.
- Expose `Part1(string input)` and `Part2`, returning a number or string. `null` means no answer was found.
  Both are listed in `Days/DayTable.cs`; day 25 has only `Part1`.
- Keep parsing separate from solving, and share work between the parts.
- Input arrives untrimmed: handle the trailing newline, and keep leading spaces if they matter.
- If the solution relies on something the puzzle doesn't guarantee, say so in a comment.

## Tests

Examples are checked in `tests/ExamplesTest.cs` with `Check` and `CheckLines`, which load them from
`examples/`. Use only the puzzle's own examples, and never paste puzzle text or inputs into tracked files.
