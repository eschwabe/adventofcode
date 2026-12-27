package advent.days

import advent.Point
import advent.readLetters

/**
 * Day 8: Space Image Format
 *
 * The color of a pixel comes from the first layer that isn't transparent there.
 */
object Day08 {
    private const val WIDTH = 25
    private const val SIZE = WIDTH * 6

    fun part1(input: String): Int {
        val layer = layers(input).minBy { layer -> layer.count { it == '0' } }
        return layer.count { it == '1' } * layer.count { it == '2' }
    }

    fun part2(input: String): String? {
        val layers = layers(input)
        val lit = (0 until SIZE).filter { pixel -> layers.first { it[pixel] != '2' }[pixel] == '1' }
        return readLetters(lit.map { Point(it % WIDTH, it / WIDTH) }.toSet())
    }

    private fun layers(input: String) = input.trim().chunked(SIZE)
}
