package advent.days

import advent.Point
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.atan2

/**
 * Day 10: Monitoring Station
 *
 * Asteroids in the same reduced direction hide behind each other. Each turn of the laser removes
 * the nearest one left in every direction.
 */
object Day10 {
    fun part1(input: String): Int {
        val asteroids = parse(input)
        return asteroids.maxOf { linesOfSight(asteroids, it).size }
    }

    fun part2(input: String): Int? {
        val asteroids = parse(input)
        val linesOfSight = asteroids.map { linesOfSight(asteroids, it) }.maxBy { it.size }
        return linesOfSight
            .flatMap { (direction, line) ->
                line.sortedBy { abs(it.x) + abs(it.y) }.mapIndexed { turn, offset -> Shot(turn, angle(direction), offset) }
            }.sortedWith(compareBy(Shot::turn, Shot::angle))
            .getOrNull(199)
            ?.let { shot ->
                val station = asteroids.maxBy { linesOfSight(asteroids, it).size }
                val target = station + shot.offset
                target.x * 100 + target.y
            }
    }

    private class Shot(
        val turn: Int,
        val angle: Double,
        val offset: Point,
    )

    /** The offsets of all other asteroids, grouped by reduced direction. */
    private fun linesOfSight(
        asteroids: List<Point>,
        station: Point,
    ) = asteroids
        .filter { it != station }
        .map { Point(it.x - station.x, it.y - station.y) }
        .groupBy { offset ->
            val divisor = gcd(abs(offset.x), abs(offset.y))
            Point(offset.x / divisor, offset.y / divisor)
        }

    /** Clockwise from straight up, in the range 0 until 2 pi. */
    private fun angle(direction: Point): Double {
        val angle = atan2(direction.x.toDouble(), -direction.y.toDouble())
        return if (angle < 0) angle + 2 * PI else angle
    }

    private tailrec fun gcd(
        a: Int,
        b: Int,
    ): Int = if (b == 0) a else gcd(b, a % b)

    private fun parse(input: String) =
        input.trim().lines().flatMapIndexed { y, line ->
            line.indices.filter { line[it] == '#' }.map { x -> Point(x, y) }
        }
}
