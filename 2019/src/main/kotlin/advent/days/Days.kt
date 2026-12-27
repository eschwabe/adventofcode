package advent.days

/** Solves one part, or returns `null` if it finds no answer. */
typealias Solver = (String) -> Any?

/** The parts of each day; day N is at index N - 1. Day 25 has only one part to solve. */
val DAYS: List<List<Solver>> =
    listOf(
        listOf(Day01::part1, Day01::part2),
        listOf(Day02::part1, Day02::part2),
        listOf(Day03::part1, Day03::part2),
        listOf(Day04::part1, Day04::part2),
        listOf(Day05::part1, Day05::part2),
        listOf(Day06::part1, Day06::part2),
        listOf(Day07::part1, Day07::part2),
        listOf(Day08::part1, Day08::part2),
        listOf(Day09::part1, Day09::part2),
        listOf(Day10::part1, Day10::part2),
        listOf(Day11::part1, Day11::part2),
        listOf(Day12::part1, Day12::part2),
        listOf(Day13::part1, Day13::part2),
        listOf(Day14::part1, Day14::part2),
        listOf(Day15::part1, Day15::part2),
        listOf(Day16::part1, Day16::part2),
        listOf(Day17::part1, Day17::part2),
        listOf(Day18::part1, Day18::part2),
        listOf(Day19::part1, Day19::part2),
        listOf(Day20::part1, Day20::part2),
        listOf(Day21::part1, Day21::part2),
        listOf(Day22::part1, Day22::part2),
        listOf(Day23::part1, Day23::part2),
        listOf(Day24::part1, Day24::part2),
        listOf(Day25::part1),
    )
