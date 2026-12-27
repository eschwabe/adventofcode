package advent

import advent.days.DAYS
import java.io.File
import kotlin.system.exitProcess
import kotlin.time.measureTimedValue

private const val USAGE = "Usage: advent <day> <part> [input_file]\n       advent verify"

fun main(args: Array<String>) {
    val error =
        when {
            args.contentEquals(arrayOf("verify")) -> verify()
            args.size in 2..3 -> run(args[0], args[1], args.getOrNull(2)?.let(::File))
            else -> USAGE
        }
    if (error != null) {
        System.err.println(error)
        exitProcess(1)
    }
}

/** Solve one part and print the answer. Returns an error message, or `null` on success. */
private fun run(
    day: String,
    part: String,
    file: File?,
): String? {
    val dayNumber = day.toIntOrNull() ?: return USAGE
    val partNumber = part.toIntOrNull() ?: return USAGE
    val parts = DAYS.getOrNull(dayNumber - 1) ?: return "There is no day $day"
    val solve = parts.getOrNull(partNumber - 1) ?: return "Day $day has no part $part to solve"
    val input = file ?: inputFile("$dayNumber.txt")
    if (!input.isFile) return "Error: $input not found"
    val answer = solve(input.readText()) ?: return "Day $day Part $part: no answer found"
    println("Day $day Part $part: $answer")
    return null
}

/**
 * Run every day against its real input and compare with the accepted answers.
 * Returns an error message if any result is wrong or missing.
 */
private fun verify(): String? {
    var problems = 0
    for ((dayIndex, parts) in DAYS.withIndex()) {
        val day = dayIndex + 1
        val input = inputFile("$day.txt").takeIf { it.isFile }?.readText()
        val answers = inputFile("$day-answers.txt").takeIf { it.isFile }?.readLines().orEmpty()
        for ((partIndex, solve) in parts.withIndex()) {
            val (actual, elapsed) = measureTimedValue { input?.let(solve)?.toString() }
            val expected = answers.getOrNull(partIndex)?.ifEmpty { null }
            val status =
                when {
                    input == null -> "MISSING input"
                    actual == null -> "MISSING solution"
                    expected == null -> "MISSING accepted answer (got $actual)"
                    actual == expected -> "pass"
                    else -> "FAIL: got $actual, expected $expected"
                }
            if (status != "pass") problems++
            println("Day ${"$day".padStart(2)} Part ${partIndex + 1}: $status [${elapsed.inWholeMilliseconds}ms]")
        }
    }
    return if (problems == 0) null else "$problems part(s) not verified"
}
