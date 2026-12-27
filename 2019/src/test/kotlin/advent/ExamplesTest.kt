package advent

import advent.days.Day01
import advent.days.Day03
import advent.days.Day06
import advent.days.Day07
import advent.days.Day10
import advent.days.Day12
import advent.days.Day14
import advent.days.Day16
import advent.days.Day18
import advent.days.Day20
import advent.days.Day24
import kotlin.test.Test

/** The puzzles' own examples. Days without a small example are covered by `verify`. */
class ExamplesTest {
    @Test
    fun day01() = checkLines("1-test.txt", Day01::part1)

    @Test
    fun day03() {
        checkExample("3-test.txt", 6, Day03::part1)
        checkExample("3-test.txt", 30, Day03::part2)
        checkExample("3-2-test.txt", 159, Day03::part1)
        checkExample("3-2-test.txt", 610, Day03::part2)
    }

    @Test
    fun day06() = checkExample("6-test.txt", 42, Day06::part1)

    @Test
    fun day07() = checkLines("7-test.txt", Day07::part1)

    @Test
    fun day10() {
        checkExample("10-test.txt", 8, Day10::part1)
        checkExample("10-2-test.txt", 210, Day10::part1)
        checkExample("10-2-test.txt", 802, Day10::part2)
    }

    @Test
    fun day12() {
        checkExample("12-test.txt", 179) { Day12.energyAfter(it, 10) }
        checkExample("12-test.txt", 2772L, Day12::part2)
        checkExample("12-2-test.txt", 1940) { Day12.energyAfter(it, 100) }
        checkExample("12-2-test.txt", 4_686_774_924, Day12::part2)
    }

    @Test
    fun day14() {
        checkExample("14-test.txt", 31L, Day14::part1)
        checkExample("14-2-test.txt", 13_312L, Day14::part1)
        checkExample("14-2-test.txt", 82_892_753L, Day14::part2)
    }

    @Test
    fun day16() = checkLines("16-test.txt", Day16::part1)

    @Test
    fun day18() {
        checkExample("18-test.txt", 8, Day18::part1)
        checkExample("18-2-test.txt", 136, Day18::part1)
        checkExample("18-3-test.txt", 81, Day18::part1)
    }

    @Test
    fun day20() {
        checkExample("20-test.txt", 23, Day20::part1)
        checkExample("20-test.txt", 26, Day20::part2)
    }

    @Test
    fun day24() {
        checkExample("24-test.txt", 2_129_920, Day24::part1)
        checkExample("24-test.txt", 99) { Day24.bugsAfter(it, 10) }
    }
}
