package advent.days

import advent.Point

/**
 * Day 20: Donut Maze
 *
 * A breadth-first search over positions, plus the depth in part 2. A shortest path never needs to
 * go deeper than the number of portals, which keeps a maze without a solution finite.
 */
object Day20 {
    fun part1(input: String) = Maze(input.lines()).solve(recursive = false)

    fun part2(input: String) = Maze(input.lines()).solve(recursive = true)

    /** A position next to a label, and whether that label is on the outside of the maze. */
    private class Gate(
        val label: String,
        val position: Point,
        val outer: Boolean,
    )

    private class Portal(
        val exit: Point,
        val depthChange: Int,
    )

    private class Maze(
        private val lines: List<String>,
    ) {
        private val gates = findGates().groupBy(Gate::label)
        private val portals = linkPortals()

        fun solve(recursive: Boolean): Int? {
            val start = gates.getValue("AA").single().position to 0
            val goal = gates.getValue("ZZ").single().position to 0
            val distances = hashMapOf(start to 0)
            val queue = ArrayDeque(listOf(start))
            while (queue.isNotEmpty()) {
                val current = queue.removeFirst()
                val distance = distances.getValue(current)
                if (current == goal) return distance
                val (position, depth) = current
                val next = position.neighbours().filter { cell(it) == '.' }.mapTo(ArrayList()) { it to depth }
                portals[position]?.let { next.add(it.exit to if (recursive) depth + it.depthChange else 0) }
                for (state in next) {
                    if (state.second in 0..portals.size && distances.putIfAbsent(state, distance + 1) == null) {
                        queue.add(state)
                    }
                }
            }
            return null
        }

        private fun cell(point: Point) = lines.getOrNull(point.y)?.getOrNull(point.x) ?: ' '

        /** Labels read left to right or top to bottom, with the open position at either end. */
        private fun findGates(): List<Gate> {
            val width = lines.maxOf { it.trimEnd().length }
            val height = lines.count { it.isNotBlank() }
            val gates = ArrayList<Gate>()
            for (y in 0 until height) {
                for (x in 0 until width) {
                    val first = Point(x, y)
                    for (direction in listOf(Point.RIGHT, Point.DOWN)) {
                        val second = first + direction
                        if (!cell(first).isLetter() || !cell(second).isLetter()) continue
                        val before = Point(x - direction.x, y - direction.y)
                        val position = if (cell(before) == '.') before else second + direction
                        val outer = x == 0 || y == 0 || second.x == width - 1 || second.y == height - 1
                        gates.add(Gate("${cell(first)}${cell(second)}", position, outer))
                    }
                }
            }
            return gates
        }

        private fun linkPortals(): Map<Point, Portal> =
            gates.values
                .filter { it.size == 2 }
                .flatMap { (a, b) -> listOf(a to b, b to a) }
                .associate { (from, to) -> from.position to Portal(to.position, if (from.outer) -1 else 1) }
    }
}
