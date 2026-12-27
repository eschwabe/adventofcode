package advent.days

import advent.Point
import kotlin.math.abs

/**
 * Day 3: Crossed Wires
 *
 * Record the first step at which each wire reaches each point, then compare the shared points.
 */
object Day03 {
    fun part1(input: String) = crossings(input).keys.minOfOrNull { abs(it.x) + abs(it.y) }

    fun part2(input: String) = crossings(input).values.minOrNull()

    /** Every point both wires visit, with their combined steps to get there. */
    private fun crossings(input: String): Map<Point, Int> {
        val (first, second) = input.trim().lines().map(::trace)
        return first.filterKeys { it in second }.mapValues { (point, steps) -> steps + second.getValue(point) }
    }

    private fun trace(wire: String): Map<Point, Int> {
        val visited = HashMap<Point, Int>()
        var position = Point(0, 0)
        var steps = 0
        for (move in wire.trim().split(',')) {
            val direction =
                when (move[0]) {
                    'U' -> Point.UP
                    'D' -> Point.DOWN
                    'L' -> Point.LEFT
                    'R' -> Point.RIGHT
                    else -> error("Unknown move $move")
                }
            repeat(move.drop(1).toInt()) {
                position += direction
                visited.putIfAbsent(position, ++steps)
            }
        }
        return visited
    }
}
