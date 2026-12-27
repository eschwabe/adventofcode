package advent

/**
 * The Intcode computer that most odd-numbered days build on.
 *
 * [advance] pauses when the program wants input that isn't queued yet, so a caller can alternate
 * between reading [output] and adding [input]. A paused computer can be copied to try alternatives.
 */
class Intcode private constructor(
    private var memory: LongArray,
    private var pointer: Int,
    private var relativeBase: Int,
    val input: ArrayDeque<Long>,
    val output: ArrayDeque<Long>,
    halted: Boolean,
) {
    var halted = halted
        private set

    constructor(program: LongArray) : this(program.copyOf(), 0, 0, ArrayDeque(), ArrayDeque(), false)

    fun copy() = Intcode(memory.copyOf(), pointer, relativeBase, ArrayDeque(input), ArrayDeque(output), halted)

    operator fun get(address: Int): Long = memory.getOrElse(address) { 0 }

    operator fun set(
        address: Int,
        value: Long,
    ) {
        if (address >= memory.size) memory = memory.copyOf(maxOf(address + 1, memory.size * 2))
        memory[address] = value
    }

    /** Runs until the program halts or needs more input. Returns `false` if [maxSteps] ran out first. */
    fun advance(maxSteps: Long = Long.MAX_VALUE): Boolean {
        var steps = 0L
        while (!halted) {
            if (steps++ == maxSteps) return false
            when (val opcode = (this[pointer] % 100).toInt()) {
                1 -> store(3, load(1) + load(2))
                2 -> store(3, load(1) * load(2))
                3 -> store(1, input.removeFirstOrNull() ?: return true)
                4 -> output.addLast(load(1)).also { pointer += 2 }
                5 -> pointer = if (load(1) != 0L) load(2).toInt() else pointer + 3
                6 -> pointer = if (load(1) == 0L) load(2).toInt() else pointer + 3
                7 -> store(3, if (load(1) < load(2)) 1 else 0)
                8 -> store(3, if (load(1) == load(2)) 1 else 0)
                9 -> relativeBase += load(1).toInt().also { pointer += 2 }
                99 -> halted = true
                else -> error("Unknown opcode $opcode at $pointer")
            }
        }
        return true
    }

    /** Queues the values, runs, and returns everything the program printed. */
    fun run(vararg values: Long): List<Long> {
        input.addAll(values.asList())
        advance()
        return takeOutput()
    }

    fun runText(text: String): String = run(*text.map { it.code.toLong() }.toLongArray()).toText()

    fun takeOutput(): List<Long> = output.toList().also { output.clear() }

    private fun load(parameter: Int) = this[address(parameter)]

    /** Writes to the last parameter of an instruction, then moves on to the next instruction. */
    private fun store(
        parameter: Int,
        value: Long,
    ) {
        this[address(parameter)] = value
        pointer += parameter + 1
    }

    private fun address(parameter: Int): Int {
        val mode = this[pointer] / MODE_DIVISORS[parameter] % 10
        val position = pointer + parameter
        return when (mode) {
            0L -> this[position].toInt()
            1L -> position
            2L -> relativeBase + this[position].toInt()
            else -> error("Unknown parameter mode $mode at $pointer")
        }
    }

    companion object {
        private val MODE_DIVISORS = longArrayOf(1, 100, 1_000, 10_000)

        fun parse(input: String): LongArray =
            input
                .trim()
                .split(',')
                .map(String::toLong)
                .toLongArray()

        fun load(input: String) = Intcode(parse(input))
    }
}

/** Decodes ASCII output, skipping the odd large number that some programs print as a result. */
fun List<Long>.toText(): String = filter { it < 128 }.joinToString("") { it.toInt().toChar().toString() }
