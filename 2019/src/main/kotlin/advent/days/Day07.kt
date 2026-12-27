package advent.days

import advent.Intcode

/**
 * Day 7: Amplification Circuit
 *
 * Try every order of the phase settings. Without feedback each amplifier halts after one signal,
 * so the same loop works for both parts.
 */
object Day07 {
    fun part1(input: String) = strongest(input, 0L..4L)

    fun part2(input: String) = strongest(input, 5L..9L)

    private fun strongest(
        input: String,
        phases: LongRange,
    ): Long {
        val program = Intcode.parse(input)
        return permutations(phases.toList()).maxOf { thrust(program, it) }
    }

    private fun thrust(
        program: LongArray,
        phases: List<Long>,
    ): Long {
        val amplifiers = phases.map { phase -> Intcode(program).also { it.input.add(phase) } }
        var signal = 0L
        while (!amplifiers.last().halted) {
            for (amplifier in amplifiers) signal = amplifier.run(signal).last()
        }
        return signal
    }

    private fun permutations(items: List<Long>): List<List<Long>> =
        if (items.isEmpty()) {
            listOf(emptyList())
        } else {
            items.flatMap { item -> permutations(items - item).map { listOf(item) + it } }
        }
}
