package advent.days

import advent.Intcode

/**
 * Day 5: Sunny with a Chance of Asteroids
 *
 * Adds input, output, jumps and comparisons to the Intcode computer. The program prints
 * test results first, and the answer last.
 */
object Day05 {
    fun part1(input: String) = Intcode.load(input).run(1).last()

    fun part2(input: String) = Intcode.load(input).run(5).last()
}
