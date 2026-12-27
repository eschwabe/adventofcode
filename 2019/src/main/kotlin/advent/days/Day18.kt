package advent.days

import advent.Point
import java.util.PriorityQueue

/**
 * Day 18: Many-Worlds Interpretation
 *
 * Reduce the maze to the distances between keys, with the doors and other keys on the way. Then
 * run Dijkstra over states of robot positions plus collected keys, both packed into one number.
 * This assumes one sensible route between any two keys, which holds for these maze-like maps.
 */
object Day18 {
    private const val KEY_BITS = 26
    private const val ROBOT_BITS = 5

    fun part1(input: String) = collectAll(input.trim().lines())

    fun part2(input: String): Int? {
        val lines = input.trim().lines()
        val starts = positions(lines) { it == '@' }
        return collectAll(if (starts.size == 1) split(lines, starts.single()) else lines)
    }

    /** Replaces the open area around the entrance with four separate entrances. */
    private fun split(
        lines: List<String>,
        centre: Point,
    ): List<String> {
        val grid = lines.map { it.toCharArray() }
        for ((dy, row) in listOf("@#@", "###", "@#@").withIndex()) {
            for ((dx, cell) in row.withIndex()) grid[centre.y + dy - 1][centre.x + dx - 1] = cell
        }
        return grid.map { it.concatToString() }
    }

    /** A key that can be walked to once all [required] keys are held. */
    private class Route(
        val key: Int,
        val distance: Int,
        val required: Int,
    )

    private class State(
        val packed: Long,
        val distance: Int,
    )

    /** The fewest steps to collect every key. */
    private fun collectAll(lines: List<String>): Int? {
        val keys = positions(lines) { it in 'a'..'z' }.sortedBy { lines[it.y][it.x] }
        val starts = positions(lines) { it == '@' }
        // Robots stand on a node: first the keys in alphabetical order, then the entrances.
        val routes = (keys + starts).map { routesFrom(lines, it) }
        val allKeys = (1L shl keys.size) - 1

        var start = 0L
        for (robot in starts.indices) start = start or ((keys.size + robot).toLong() shl shift(robot))
        val best = hashMapOf(start to 0)
        val queue = PriorityQueue<State>(compareBy { it.distance })
        queue.add(State(start, 0))
        while (queue.isNotEmpty()) {
            val state = queue.remove()
            if (state.distance > best.getValue(state.packed)) continue
            val held = state.packed and ((1L shl KEY_BITS) - 1)
            if (held == allKeys) return state.distance
            for (robot in starts.indices) {
                val node = (state.packed shr shift(robot)).toInt() and ((1 shl ROBOT_BITS) - 1)
                for (route in routes[node]) {
                    if (held shr route.key and 1 == 1L || route.required and held.toInt().inv() != 0) continue
                    val moved = state.packed xor ((node xor route.key).toLong() shl shift(robot))
                    val next = moved or (1L shl route.key)
                    val distance = state.distance + route.distance
                    if (distance < (best[next] ?: Int.MAX_VALUE)) {
                        best[next] = distance
                        queue.add(State(next, distance))
                    }
                }
            }
        }
        return null
    }

    private fun shift(robot: Int) = KEY_BITS + ROBOT_BITS * robot

    /**
     * The nearest route to every reachable key. Keys on the way count as required, because picking
     * those up first is never worse.
     */
    private fun routesFrom(
        lines: List<String>,
        start: Point,
    ): List<Route> =
        buildList {
            val seen = hashSetOf(start)
            val queue = ArrayDeque(listOf(Triple(start, 0, 0)))
            while (queue.isNotEmpty()) {
                val (position, distance, required) = queue.removeFirst()
                val cell = lines[position.y][position.x]
                val bit = if (cell.isLetter()) 1 shl (cell.lowercaseChar() - 'a') else 0
                if (cell.isLowerCase() && distance > 0) add(Route(cell - 'a', distance, required))
                for (next in position.neighbours()) {
                    if (lines[next.y][next.x] != '#' && seen.add(next)) {
                        queue.add(Triple(next, distance + 1, required or bit))
                    }
                }
            }
        }

    private fun positions(
        lines: List<String>,
        matches: (Char) -> Boolean,
    ) = lines.flatMapIndexed { y, line -> line.indices.filter { matches(line[it]) }.map { Point(it, y) } }
}
