package advent.days

import advent.Intcode
import advent.Point
import advent.readLetters

/**
 * Day 11: Space Police
 *
 * An Intcode program drives a painting robot that sees the color of the panel below it.
 */
object Day11 {
    fun part1(input: String) = paint(input, 0).size

    fun part2(input: String) = readLetters(paint(input, 1).filterValues { it == 1L }.keys)

    /** The final color of every panel painted at least once. */
    private fun paint(
        input: String,
        startColor: Long,
    ): Map<Point, Long> {
        val robot = Intcode.load(input)
        val panels = HashMap<Point, Long>()
        var position = Point(0, 0)
        var direction = Point.UP
        var color = startColor
        while (true) {
            val output = robot.run(color)
            if (output.isEmpty()) return panels
            val (paint, turn) = output
            panels[position] = paint
            direction = if (turn == 0L) direction.turnLeft() else direction.turnRight()
            position += direction
            color = panels[position] ?: 0
        }
    }
}
