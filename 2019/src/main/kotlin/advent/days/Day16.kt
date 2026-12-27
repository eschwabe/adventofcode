package advent.days

import kotlin.math.abs

/**
 * Day 16: Flawed Frequency Transmission
 *
 * Running totals make each block of equal pattern values a single subtraction. In the second half
 * of the signal the pattern is all ones after the diagonal, so each digit is just the sum of the
 * digits from there on. Part 2 relies on the message being in that half.
 */
object Day16 {
    private const val PHASES = 100

    fun part1(input: String): String {
        var signal = parse(input)
        repeat(PHASES) { signal = phase(signal) }
        return signal.take(8).joinToString("")
    }

    fun part2(input: String): String {
        val digits = parse(input)
        val offset = input.take(7).toInt()
        val length = digits.size * 10_000
        require(offset >= length / 2) { "the message must be in the second half of the signal" }
        val signal = IntArray(length - offset) { digits[(offset + it) % digits.size] }
        repeat(PHASES) {
            for (i in signal.size - 2 downTo 0) signal[i] = (signal[i] + signal[i + 1]) % 10
        }
        return signal.take(8).joinToString("")
    }

    private fun phase(signal: IntArray): IntArray {
        val totals = signal.runningFold(0, Int::plus)

        fun sum(
            from: Int,
            length: Int,
        ) = totals[minOf(from + length, signal.size)] - totals[minOf(from, signal.size)]

        return IntArray(signal.size) { index ->
            val width = index + 1
            var total = 0
            for (start in index until signal.size step 4 * width) {
                total += sum(start, width) - sum(start + 2 * width, width)
            }
            abs(total) % 10
        }
    }

    private fun parse(input: String) = input.trim().map(Char::digitToInt).toIntArray()
}
