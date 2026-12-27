package advent.days

import advent.Intcode

/**
 * Day 2: 1202 Program Alarm
 *
 * The two unknowns are each below 100, so part 2 can simply try every pair.
 */
object Day02 {
    private const val TARGET = 19_690_720L

    fun part1(input: String) = run(Intcode.parse(input), 12, 2)

    fun part2(input: String): Int? {
        val program = Intcode.parse(input)
        return (0..9_999).firstOrNull { run(program, it / 100, it % 100) == TARGET }
    }

    private fun run(
        program: LongArray,
        noun: Int,
        verb: Int,
    ): Long {
        val computer = Intcode(program)
        computer[1] = noun.toLong()
        computer[2] = verb.toLong()
        computer.advance()
        return computer[0]
    }
}
