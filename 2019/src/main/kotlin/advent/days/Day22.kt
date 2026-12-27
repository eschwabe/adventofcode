package advent.days

import java.math.BigInteger

/**
 * Day 22: Slam Shuffle
 *
 * Every technique moves the card at position x to `a * x + b`, modulo the deck size. Such steps
 * combine into one of the same form, so a whole shuffle can be repeated by squaring. Part 2 needs
 * the reverse, which exists because its deck size is prime.
 */
object Day22 {
    fun part1(input: String) = shuffle(input, 10_007.toBigInteger()).apply(2_019.toBigInteger())

    fun part2(input: String): BigInteger {
        val size = 119_315_717_514_047.toBigInteger()
        return shuffle(input, size).repeat(101_741_582_076_661).inverse().apply(2_020.toBigInteger())
    }

    private class Shuffle(
        val a: BigInteger,
        val b: BigInteger,
        val size: BigInteger,
    ) {
        fun apply(position: BigInteger): BigInteger = (a * position + b).mod(size)

        fun then(next: Shuffle) = Shuffle((a * next.a).mod(size), next.apply(b), size)

        fun repeat(times: Long): Shuffle =
            when {
                times == 0L -> Shuffle(BigInteger.ONE, BigInteger.ZERO, size)
                times % 2 == 0L -> then(this).repeat(times / 2)
                else -> then(this).repeat(times / 2).then(this)
            }

        fun inverse(): Shuffle {
            val inverse = a.modInverse(size)
            return Shuffle(inverse, (-b * inverse).mod(size), size)
        }
    }

    private fun shuffle(
        input: String,
        size: BigInteger,
    ) = input
        .trim()
        .lines()
        .map { line ->
            val number = line.substringAfterLast(' ').toBigIntegerOrNull() ?: BigInteger.ZERO
            when {
                line.startsWith("deal into") -> Shuffle(-BigInteger.ONE, -BigInteger.ONE, size)
                line.startsWith("cut") -> Shuffle(BigInteger.ONE, -number, size)
                line.startsWith("deal with") -> Shuffle(number, BigInteger.ZERO, size)
                else -> error("Unknown technique: $line")
            }
        }.reduce(Shuffle::then)
}
