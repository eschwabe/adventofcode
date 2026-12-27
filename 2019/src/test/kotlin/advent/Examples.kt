package advent

import java.io.File
import kotlin.test.assertEquals

/** Load one of the puzzle's own examples. Gradle runs everything from `2019/`. */
fun example(name: String): String = File("examples", name).readText()

/** Check a part against an example file that holds one puzzle input. */
fun checkExample(
    name: String,
    expected: Any,
    solve: (String) -> Any?,
) = assertEquals(expected, solve(example(name)))

/** Check a part against an example file where each line is an input, a space and its answer. */
fun checkLines(
    name: String,
    solve: (String) -> Any?,
) {
    for (line in example(name).trim().lines()) {
        val (input, expected) = line.split(' ')
        assertEquals(expected, solve(input).toString(), "input $input")
    }
}
