package advent.days

/**
 * Day 14: Space Stoichiometry
 *
 * Work back from the fuel, keeping leftovers for later reactions. The ore needed only grows with
 * the fuel, so part 2 is a binary search.
 */
object Day14 {
    private const val ORE_SUPPLY = 1_000_000_000_000L

    fun part1(input: String) = oreFor(parse(input), 1)

    fun part2(input: String): Long {
        val reactions = parse(input)
        var enough = 0L
        var tooMuch = 1L
        while (oreFor(reactions, tooMuch) <= ORE_SUPPLY) tooMuch *= 2
        while (tooMuch - enough > 1) {
            val middle = (enough + tooMuch) / 2
            if (oreFor(reactions, middle) <= ORE_SUPPLY) enough = middle else tooMuch = middle
        }
        return enough
    }

    private class Reaction(
        val produced: Long,
        val ingredients: Map<String, Long>,
    )

    private fun oreFor(
        reactions: Map<String, Reaction>,
        fuel: Long,
    ): Long {
        val leftovers = HashMap<String, Long>()

        fun make(
            chemical: String,
            amount: Long,
        ): Long {
            if (chemical == "ORE") return amount
            val reaction = reactions.getValue(chemical)
            val missing = amount - (leftovers[chemical] ?: 0)
            val batches = if (missing > 0) (missing + reaction.produced - 1) / reaction.produced else 0
            leftovers[chemical] = batches * reaction.produced - missing
            return if (batches == 0L) 0 else reaction.ingredients.entries.sumOf { (name, count) -> make(name, count * batches) }
        }

        return make("FUEL", fuel)
    }

    private fun parse(input: String) =
        input.trim().lines().associate { line ->
            val amounts =
                Regex("(\\d+) ([A-Z]+)")
                    .findAll(line)
                    .map { it.groupValues[2] to it.groupValues[1].toLong() }
                    .toList()
            val (name, produced) = amounts.last()
            name to Reaction(produced, amounts.dropLast(1).toMap())
        }
}
