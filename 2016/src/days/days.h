// One namespace per day, plus the table the runner uses to find them.
#pragma once

#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "point.h"

namespace advent {

/// The result of one part, or nothing if no answer was found.
using Answer = std::optional<std::string>;

using Solver = Answer (*)(std::string_view input);

/// The parts of each day; day N is at index N - 1. Day 25 has only one part to solve.
const std::vector<std::vector<Solver>>& days();

// Besides its two parts, a day declares whatever its puzzle's examples need to be checked.

namespace day01 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day01

namespace day02 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day02

namespace day03 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day03

namespace day04 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
/// A room name shifted forwards by its sector ID, with dashes turned into spaces.
std::string decrypt(std::string_view name, int sector);
}  // namespace day04

namespace day05 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day05

namespace day06 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day06

namespace day07 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day07

namespace day08 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day08

namespace day09 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day09

namespace day10 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
/// The bot that compares the chips with these two values.
std::optional<int> comparing_bot(std::string_view input, int low, int high);
}  // namespace day10

namespace day11 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day11

namespace day12 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day12

namespace day13 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
/// Fewest steps from the start to `target`.
std::optional<int> fewest_steps(std::string_view input, Point target);
}  // namespace day13

namespace day14 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day14

namespace day15 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day15

namespace day16 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
/// The checksum of a disk of this size after filling it.
std::string checksum(std::string_view input, std::size_t disk_size);
}  // namespace day16

namespace day17 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day17

namespace day18 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
/// Safe tiles in the first `rows` rows.
std::int64_t safe_tiles(std::string_view input, int rows);
}  // namespace day18

namespace day19 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day19

namespace day20 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
/// The addresses that no range blocks.
struct Allowed {
    std::optional<std::int64_t> lowest;
    std::int64_t count = 0;
};
/// Checks the addresses from 0 to `highest`.
Allowed allowed(std::string_view input, std::int64_t highest);
}  // namespace day20

namespace day21 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
/// `password` after every operation.
std::string scramble(std::string_view input, std::string password);
/// The password that `scramble` turns into `scrambled`.
std::string unscramble(std::string_view input, std::string scrambled);
}  // namespace day21

namespace day22 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day22

namespace day23 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day23

namespace day24 {
Answer part1(std::string_view input);
Answer part2(std::string_view input);
}  // namespace day24

namespace day25 {
Answer part1(std::string_view input);
}  // namespace day25

}  // namespace advent
