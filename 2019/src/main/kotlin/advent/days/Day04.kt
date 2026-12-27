package advent.days

/**
 * Day 4: Secure Container
 *
 * When the digits never decrease, equal digits are always adjacent, so counting each digit
 * is enough to find the groups.
 */
object Day04 {
    fun part1(input: String) = count(input) { it >= 2 }

    fun part2(input: String) = count(input) { it == 2 }

    private fun count(
        input: String,
        groupMatches: (Int) -> Boolean,
    ): Int {
        val (low, high) = input.trim().split('-').map(String::toInt)
        return (low..high).map(Int::toString).count { password ->
            password.zipWithNext().all { (a, b) -> a <= b } &&
                password
                    .groupingBy { it }
                    .eachCount()
                    .values
                    .any(groupMatches)
        }
    }
}
