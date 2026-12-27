package advent.days

/**
 * Day 1: The Tyranny of the Rocket Equation
 *
 * Part 2 repeats the fuel formula on its own result until nothing more is needed.
 */
object Day01 {
    fun part1(input: String) = masses(input).sumOf(::fuel)

    fun part2(input: String) =
        masses(input).sumOf { mass ->
            generateSequence(fuel(mass), ::fuel).takeWhile { it > 0 }.sum()
        }

    private fun fuel(mass: Int) = mass / 3 - 2

    private fun masses(input: String) = input.trim().lines().map(String::toInt)
}
