package advent.days

/**
 * Day 6: Universal Orbit Map
 *
 * Each object orbits one other, so the map is a tree. The transfers between two objects are the
 * parts of their paths to the root that they don't share.
 */
object Day06 {
    fun part1(input: String): Int {
        val parents = parse(input)
        return parents.keys.sumOf { path(parents, it).size }
    }

    fun part2(input: String): Int {
        val parents = parse(input)
        val you = path(parents, "YOU").toSet()
        val santa = path(parents, "SAN").toSet()
        return (you - santa).size + (santa - you).size
    }

    /** Everything the object orbits, directly or indirectly. */
    private fun path(
        parents: Map<String, String>,
        start: String,
    ) = generateSequence(parents[start], parents::get).toList()

    private fun parse(input: String) =
        input.trim().lines().associate { line ->
            val (parent, child) = line.trim().split(')')
            child to parent
        }
}
