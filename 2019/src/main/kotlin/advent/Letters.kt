package advent

/** The site's block capitals: six rows of four columns each, joined top to bottom. */
private val GLYPHS =
    mapOf(
        ".##.#..##..######..##..#" to 'A',
        "###.#..####.#..##..####." to 'B',
        ".##.#..##...#...#..#.##." to 'C',
        "#####...###.#...#...####" to 'E',
        "#####...###.#...#...#..." to 'F',
        ".##.#..##...#.###..#.###" to 'G',
        "#..##..######..##..##..#" to 'H',
        ".###..#...#...#...#..###" to 'I',
        "..##...#...#...##..#.##." to 'J',
        "#..##.#.##..#.#.#.#.#..#" to 'K',
        "#...#...#...#...#...####" to 'L',
        ".##.#..##..##..##..#.##." to 'O',
        "###.#..##..####.#...#..." to 'P',
        "###.#..##..####.#.#.#..#" to 'R',
        ".####...#....##....####." to 'S',
        "#..##..##..##..##..#.##." to 'U',
        // Y is five columns wide, so its last column is missing here.
        "#...#....#.#..#...#...#." to 'Y',
        "####...#..#..#..#...####" to 'Z',
    )

/** Reads the capitals drawn by the lit pixels, or returns `null` if any of them is unknown. */
fun readLetters(lit: Set<Point>): String? {
    if (lit.isEmpty()) return null
    val left = lit.minOf { it.x }
    val top = lit.minOf { it.y }
    return (left..lit.maxOf { it.x } step 5)
        .map { start ->
            val pixels =
                (top until top + 6).flatMap { y ->
                    (start until start + 4).map { x -> if (Point(x, y) in lit) '#' else '.' }
                }
            GLYPHS[pixels.joinToString("")] ?: return null
        }.joinToString("")
}
