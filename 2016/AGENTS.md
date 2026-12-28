# Advent of Code 2016 - Agent Guide

Solutions are in C++20, standard library only. Ask before adding a dependency.

## Structure

```
2016/
├── CMakeLists.txt    # picks up new files in src/ and src/days/ by itself
├── examples/         # the puzzles' own examples
│   └── N-test.txt        (N-2-test.txt, N-3-test.txt for further ones)
├── inputs/           # never committed here
│   ├── N.txt             real input
│   └── N-answers.txt     accepted answers, one per line
├── src/
│   ├── main.cpp          # runner
│   ├── advent.h          # reading files and picking text apart
│   ├── assembunny.h      # the computer used by days 12, 23 and 25
│   ├── letters.h         # reads the block capitals drawn by day 8
│   ├── md5.h             # the hash used by days 5, 14 and 17
│   ├── parallel.h        # spreads work over threads
│   ├── point.h           # grid positions and directions
│   └── days/             # days.h, days.cpp (day table) and dayNN.cpp (one file per day)
└── tests/examples_test.cpp
```

## Commands

Run from `2016/`.

```bash
cmake -B build && cmake --build build --parallel
build/advent <day> <part> [input_file]      # defaults to inputs/<day>.txt
build/advent verify                         # every day against accepted answers
ctest --test-dir build --output-on-failure  # puzzle examples
```

CI also checks formatting and runs clang-tidy, both at the version pinned in `.github/workflows/ci.yml`. Other versions can disagree with it. Install them with `pipx install clang-format==<version>` and `pipx install clang-tidy==<version>`:

```bash
clang-format -i src/*.cpp src/*.h src/days/* tests/*.cpp
run-clang-tidy.py -clang-tidy-binary "$(which clang-tidy)" -p build -quiet
```

## Day files

- Start with a `// Day N: Title` comment and a line or two on the key insight.
- Each day is a namespace `advent::dayNN` with `Answer part1(std::string_view input)` and `part2`. `std::nullopt` means no answer was found.
  Both are declared in `days/days.h` and listed in `days/days.cpp`; day 25 has only `part1`.
- Everything else goes in an unnamed namespace, except what the examples need, which `days/days.h` also declares.
- Keep parsing separate from solving, and share work between the parts. Throw `std::invalid_argument` for input that doesn't parse.
- Input arrives untrimmed: handle the trailing newline.
- If the solution relies on something the puzzle doesn't guarantee, say so in a comment.

## Tests

Examples are checked in `tests/examples_test.cpp` with `check_example` and `check_lines`, which load them from
`examples/`. Use only the puzzle's own examples, and never paste puzzle text or inputs into tracked files.
