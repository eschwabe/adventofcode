package advent

import kotlin.test.assertEquals
import kotlin.test.fail

/**
 * Load an example, or `null` (with a note) if it isn't on this machine.
 *
 * Set `AOC_REQUIRE_INPUTS=1` to make a missing file fail the test instead.
 */
fun example(name: String): String? {
    val file = inputFile(name)
    if (file.isFile) return file.readText()
    if (System.getenv("AOC_REQUIRE_INPUTS") == "1") fail("missing required input $file")
    System.err.println("SKIPPED: $file not found")
    return null
}

/** Check a part against an example file that holds one puzzle input. */
fun checkExample(
    name: String,
    expected: Any,
    solve: (String) -> Any?,
) {
    val input = example(name) ?: return
    assertEquals(expected, solve(input))
}

/** Check a part against an example file where each line is an input, a space and its answer. */
fun checkLines(
    name: String,
    solve: (String) -> Any?,
) {
    val lines = example(name)?.trim()?.lines() ?: return
    for (line in lines) {
        val (input, expected) = line.split(' ')
        assertEquals(expected, solve(input).toString(), "input $input")
    }
}
