package advent.days

import kotlin.math.abs
import kotlin.math.sign

/**
 * Day 12: The N-Body Problem
 *
 * The axes never affect each other, so each repeats on its own schedule and the whole system
 * repeats at their least common multiple. Every step can be undone, so the first state to
 * repeat is always the initial one.
 */
object Day12 {
    fun part1(input: String) = energyAfter(input, 1_000)

    fun energyAfter(
        input: String,
        steps: Int,
    ): Int {
        val axes = parse(input)
        repeat(steps) { axes.forEach(Axis::step) }
        return axes[0].positions.indices.sumOf { moon ->
            axes.sumOf { abs(it.positions[moon]) } * axes.sumOf { abs(it.velocities[moon]) }
        }
    }

    fun part2(input: String) = parse(input).map(Axis::period).reduce { a, b -> a / gcd(a, b) * b }

    /** The positions and velocities of all moons along one axis. */
    private class Axis(
        val positions: IntArray,
    ) {
        val velocities = IntArray(positions.size)

        fun step() {
            for (moon in positions.indices) {
                velocities[moon] += positions.sumOf { (it - positions[moon]).sign }
            }
            for (moon in positions.indices) positions[moon] += velocities[moon]
        }

        fun period(): Long {
            val start = positions.copyOf()
            var steps = 0L
            do {
                step()
                steps++
            } while (velocities.any { it != 0 } || !positions.contentEquals(start))
            return steps
        }
    }

    private tailrec fun gcd(
        a: Long,
        b: Long,
    ): Long = if (b == 0L) a else gcd(b, a % b)

    private fun parse(input: String): List<Axis> {
        val moons =
            input.trim().lines().map { line ->
                Regex("-?\\d+").findAll(line).map { it.value.toInt() }.toList()
            }
        return (0..2).map { axis -> Axis(IntArray(moons.size) { moons[it][axis] }) }
    }
}
