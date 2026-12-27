package advent.days

import advent.Intcode
import kotlin.math.sign

/**
 * Day 13: Care Package
 *
 * Following the ball with the paddle never misses, so the game plays itself.
 */
object Day13 {
    private const val BLOCK = 2L
    private const val PADDLE = 3L
    private const val BALL = 4L

    fun part1(input: String) =
        Intcode
            .load(input)
            .run()
            .chunked(3)
            .filter { (_, _, tile) -> tile == BLOCK }
            .distinct()
            .size

    fun part2(input: String): Long {
        val game = Intcode.load(input)
        game[0] = 2
        var score = 0L
        var ball = 0L
        var paddle = 0L
        while (true) {
            for ((x, _, value) in game.takeOutput().chunked(3)) {
                when {
                    x == -1L -> score = value
                    value == BALL -> ball = x
                    value == PADDLE -> paddle = x
                }
            }
            if (game.halted) return score
            game.input.add((ball - paddle).sign.toLong())
            game.advance()
        }
    }
}
