package advent.days

import advent.Intcode
import advent.toText

/**
 * Day 25: Cryostasis
 *
 * Plays the text adventure: walk through every room picking up whatever is safe, then try each
 * combination of items at the checkpoint. A copy of the game tests every item and combination
 * first, so nothing that ends or blocks the game reaches the real one.
 */
object Day25 {
    private const val CHECKPOINT = "Security Checkpoint"
    private const val MAX_STEPS = 1_000_000L
    private val OPPOSITE = mapOf("north" to "south", "south" to "north", "east" to "west", "west" to "east")

    fun part1(input: String): String? = Explorer(Intcode.load(input)).findPassword()

    private class Explorer(
        private val game: Intcode,
    ) {
        private val items = ArrayList<String>()
        private var pathToCheckpoint = emptyList<String>()
        private var sensorDoor: String? = null

        fun findPassword(): String? {
            explore(game.runText(""), emptyList())
            val door = sensorDoor ?: return null
            pathToCheckpoint.forEach { game.command(it) }
            return (0 until (1 shl items.size)).firstNotNullOfOrNull { dropped ->
                val attempt = game.copy()
                items.filterIndexed { index, _ -> dropped shr index and 1 == 1 }.forEach { attempt.command("drop $it") }
                Regex("\\d{4,}").find(attempt.command(door))?.value
            }
        }

        /** Visits every room beyond this one and returns here. The ship's map has no loops. */
        private fun explore(
            room: String,
            path: List<String>,
        ) {
            val wayBack = path.lastOrNull()?.let(OPPOSITE::getValue)
            val doors = listed(room, "Doors here lead:")
            val onward = doors.filter { it != wayBack }
            if (CHECKPOINT in room) {
                pathToCheckpoint = path
                sensorDoor = onward.single()
                return
            }
            for (item in listed(room, "Items here:")) {
                if (isSafe(item, doors.first())) {
                    game.command("take $item")
                    items.add(item)
                }
            }
            for (door in onward) {
                explore(game.command(door), path + door)
                game.command(OPPOSITE.getValue(door))
            }
        }

        /** Whether the game carries on normally, and still lets us leave, after taking the item. */
        private fun isSafe(
            item: String,
            door: String,
        ): Boolean {
            val trial = game.copy()
            trial.input.addAll("take $item\n$door\n".map { it.code.toLong() })
            return trial.advance(MAX_STEPS) &&
                !trial.halted &&
                "Doors here lead:" in trial.takeOutput().toText()
        }

        private fun Intcode.command(text: String) = runText(text + "\n")

        private fun listed(
            room: String,
            heading: String,
        ) = room
            .substringAfter(heading, "")
            .trimStart()
            .lines()
            .takeWhile { it.startsWith("- ") }
            .map { it.removePrefix("- ") }
    }
}
