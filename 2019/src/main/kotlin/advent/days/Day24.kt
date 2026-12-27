package advent.days

/**
 * Day 24: Planet of Discord
 *
 * A 5x5 grid fits in the bits of one number, which is also its biodiversity rating. In part 2 the
 * middle tile is another grid, so tiles next to it touch a whole edge one level down.
 */
object Day24 {
    private const val SIZE = 5
    private const val TILES = SIZE * SIZE
    private const val MIDDLE = TILES / 2

    fun part1(input: String): Int {
        val seen = HashSet<Int>()
        return generateSequence(parse(input)) { grid ->
            evolve(grid) { tile -> flatNeighbours(tile).count { grid.hasBug(it) } }
        }.first { !seen.add(it) }
    }

    fun part2(input: String) = bugsAfter(input, 200)

    fun bugsAfter(
        input: String,
        minutes: Int,
    ): Int {
        // Bugs spread at most one level every two minutes, so this leaves room at both ends.
        val middleLevel = minutes / 2 + 2
        var levels = IntArray(2 * middleLevel + 1)
        levels[middleLevel] = parse(input) and (1 shl MIDDLE).inv()
        repeat(minutes) {
            levels =
                IntArray(levels.size) { level ->
                    evolve(levels[level]) { tile ->
                        RECURSIVE_NEIGHBOURS[tile].count { (change, other) ->
                            (levels.getOrNull(level + change) ?: 0).hasBug(other)
                        }
                    }
                }
        }
        return levels.sumOf(Int::countOneBits)
    }

    private fun Int.hasBug(tile: Int) = this shr tile and 1 == 1

    private fun evolve(
        grid: Int,
        countNeighbours: (Int) -> Int,
    ) = (0 until TILES)
        .filter { tile ->
            val neighbours = countNeighbours(tile)
            neighbours == 1 || (neighbours == 2 && !grid.hasBug(tile))
        }.sumOf { 1 shl it }

    private fun flatNeighbours(tile: Int) =
        buildList {
            if (tile >= SIZE) add(tile - SIZE)
            if (tile < TILES - SIZE) add(tile + SIZE)
            if (tile % SIZE > 0) add(tile - 1)
            if (tile % SIZE < SIZE - 1) add(tile + 1)
        }

    /** For each tile, the level change (-1 is outwards) and tile number of its neighbours. */
    private val RECURSIVE_NEIGHBOURS =
        List(TILES) { tile ->
            val row = tile / SIZE
            val column = tile % SIZE
            buildList {
                if (tile == MIDDLE) return@buildList
                flatNeighbours(tile).filter { it != MIDDLE }.forEach { add(0 to it) }
                if (row == 0) add(-1 to MIDDLE - SIZE)
                if (row == SIZE - 1) add(-1 to MIDDLE + SIZE)
                if (column == 0) add(-1 to MIDDLE - 1)
                if (column == SIZE - 1) add(-1 to MIDDLE + 1)
                for (i in 0 until SIZE) {
                    when (tile) {
                        MIDDLE - SIZE -> add(1 to i)
                        MIDDLE + SIZE -> add(1 to TILES - SIZE + i)
                        MIDDLE - 1 -> add(1 to i * SIZE)
                        MIDDLE + 1 -> add(1 to i * SIZE + SIZE - 1)
                    }
                }
            }
        }

    private fun parse(input: String) =
        input
            .filter { it in ".#?" }
            .withIndex()
            .filter { it.value == '#' }
            .sumOf { 1 shl it.index }
}
