package advent.days

import advent.Intcode

/**
 * Day 21: Springdroid Adventure
 *
 * Jump if there is a hole within three tiles and ground to land on. With the longer sensors, also
 * check that the droid can step or jump again after landing.
 */
object Day21 {
    /** `J = !(A && B && C) && D` */
    private val JUMP = listOf("OR A T", "AND B T", "AND C T", "NOT T J", "AND D J")

    /** `J = J && (E || H)`. T is still set from above only when J is already false. */
    private val CAN_CONTINUE = listOf("OR E T", "OR H T", "AND T J")

    fun part1(input: String) = damage(input, JUMP + "WALK")

    fun part2(input: String) = damage(input, JUMP + CAN_CONTINUE + "RUN")

    /** The hull damage, or `null` if the droid fell and printed a picture instead. */
    private fun damage(
        input: String,
        script: List<String>,
    ): Long? {
        val text = script.joinToString("") { it + "\n" }
        return Intcode
            .load(input)
            .run(*text.map { it.code.toLong() }.toLongArray())
            .last()
            .takeIf { it > 127 }
    }
}
