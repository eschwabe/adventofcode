package advent.days

import advent.Intcode
import advent.Point
import advent.toText

/**
 * Day 17: Set and Forget
 *
 * Going straight on at every crossing visits the whole scaffold. Backtracking then finds three
 * short routines that the path can be split into.
 */
object Day17 {
    private const val MAX_ROUTINE_LENGTH = 20

    fun part1(input: String): Int {
        val scaffold = Camera(Intcode.load(input).run().toLines()).scaffold
        return scaffold.filter { point -> point.neighbours().all { it in scaffold } }.sumOf { it.x * it.y }
    }

    fun part2(input: String): Long? {
        val path = Camera(Intcode.load(input).run().toLines()).path()
        val routines = findRoutines(path, emptyList()) ?: return null
        val robot = Intcode.load(input)
        robot[0] = 2
        val commands = listOf(mainRoutine(path, routines)) + routines.map { it.joinToString(",") } + "n"
        val text = commands.joinToString("") { it + "\n" }
        return robot.run(*text.map { it.code.toLong() }.toLongArray()).last()
    }

    /** The scaffold and the robot, as seen by the camera. */
    private class Camera(
        lines: List<String>,
    ) {
        private val cells =
            lines
                .flatMapIndexed { y, line -> line.mapIndexed { x, cell -> Point(x, y) to cell } }
                .filter { (_, cell) -> cell in "#^v<>" }
                .toMap()

        val scaffold get() = cells.keys

        /** The moves along the scaffold, such as `L`, `10`, `R`, `8`. */
        fun path(): List<String> {
            var (position, robot) = cells.entries.first { it.value != '#' }
            var direction = Point.DIRECTIONS["^v<>".indexOf(robot)]
            return buildList {
                while (true) {
                    val turn =
                        when {
                            position + direction.turnLeft() in scaffold -> "L"
                            position + direction.turnRight() in scaffold -> "R"
                            else -> break
                        }
                    direction = if (turn == "L") direction.turnLeft() else direction.turnRight()
                    var steps = 0
                    while (position + direction in scaffold) {
                        position += direction
                        steps++
                    }
                    add(turn)
                    add(steps.toString())
                }
            }
        }
    }

    /** Extends [found] to three routines that together cover the rest of the path. */
    private fun findRoutines(
        path: List<String>,
        found: List<List<String>>,
    ): List<List<String>>? {
        val covered = cover(path, found).sumOf { found[it].size }
        val rest = path.drop(covered)
        if (rest.isEmpty()) return found + List(3 - found.size) { emptyList() }
        if (found.size == 3) return null
        return (2..rest.size step 2)
            .asSequence()
            .map { rest.take(it) }
            .takeWhile { it.joinToString(",").length <= MAX_ROUTINE_LENGTH }
            .firstNotNullOfOrNull { findRoutines(path, found + listOf(it)) }
    }

    private fun mainRoutine(
        path: List<String>,
        routines: List<List<String>>,
    ) = cover(path, routines).joinToString(",") { "ABC"[it].toString() }

    /** The routines that match from the start of the path, by index, for as long as one does. */
    private fun cover(
        path: List<String>,
        routines: List<List<String>>,
    ): List<Int> =
        buildList {
            var rest = path
            while (rest.isNotEmpty()) {
                val index = routines.indexOfFirst { it.isNotEmpty() && rest.take(it.size) == it }
                if (index < 0) break
                add(index)
                rest = rest.drop(routines[index].size)
            }
        }

    private fun List<Long>.toLines() = toText().trim().lines()
}
