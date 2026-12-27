package advent.days

import advent.Intcode
import advent.Point

/**
 * Day 15: Oxygen System
 *
 * A breadth-first search that copies the droid at every step, so it never has to walk back.
 * Searching again from the oxygen system gives the time the oxygen needs to spread.
 */
object Day15 {
    private const val WALL = 0L
    private const val OXYGEN = 2L

    fun part1(input: String) = findOxygen(input)?.distance

    fun part2(input: String): Int? {
        val oxygen = findOxygen(input) ?: return null
        return explore(oxygen.droid).last().distance
    }

    private class Visit(
        val droid: Intcode,
        val position: Point,
        val distance: Int,
        val status: Long,
    )

    private fun findOxygen(input: String) = explore(Intcode.load(input)).find { it.status == OXYGEN }

    /** Every open position the droid can reach, nearest first. */
    private fun explore(start: Intcode) =
        sequence {
            val origin = Point(0, 0)
            val seen = hashSetOf(origin)
            val queue = ArrayDeque(listOf(Visit(start, origin, 0, 1)))
            while (queue.isNotEmpty()) {
                val visit = queue.removeFirst()
                yield(visit)
                // The droid's commands 1 to 4 are north, south, west and east.
                for ((index, position) in visit.position.neighbours().withIndex()) {
                    if (!seen.add(position)) continue
                    val droid = visit.droid.copy()
                    val status = droid.run(index + 1L).single()
                    if (status != WALL) queue.add(Visit(droid, position, visit.distance + 1, status))
                }
            }
        }
}
