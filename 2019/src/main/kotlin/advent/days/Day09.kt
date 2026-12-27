package advent.days

import advent.Intcode

/**
 * Day 9: Sensor Boost
 *
 * Completes the Intcode computer with relative addressing, large numbers and extra memory.
 */
object Day09 {
    fun part1(input: String) = Intcode.load(input).run(1).single()

    fun part2(input: String) = Intcode.load(input).run(2).single()
}
