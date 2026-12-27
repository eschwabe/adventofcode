package advent.days

import advent.Intcode

/**
 * Day 19: Tractor Beam
 *
 * Follow the beam's lower-left edge down. The first square to fit has its bottom-left corner on
 * that edge and its top-right corner still inside the beam.
 */
object Day19 {
    private const val SHIP = 100

    fun part1(input: String): Int {
        val program = Intcode.parse(input)
        return (0 until 50).sumOf { y -> (0 until 50).count { x -> isPulled(program, x, y) } }
    }

    fun part2(input: String): Int {
        val program = Intcode.parse(input)
        var x = 0
        var bottom = SHIP - 1
        while (true) {
            while (!isPulled(program, x, bottom)) x++
            val top = bottom - SHIP + 1
            if (isPulled(program, x + SHIP - 1, top)) return x * 10_000 + top
            bottom++
        }
    }

    private fun isPulled(
        program: LongArray,
        x: Int,
        y: Int,
    ) = Intcode(program).run(x.toLong(), y.toLong()).single() == 1L
}
