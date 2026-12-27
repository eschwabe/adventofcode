package advent.days

import advent.Intcode

/**
 * Day 23: Category Six
 *
 * Run the computers in turn, each until it waits for more input. The network is idle once a full
 * round delivers nothing and sends nothing.
 */
object Day23 {
    private const val COMPUTERS = 50
    private const val NAT = 255

    fun part1(input: String) = natPackets(input).first().y

    fun part2(input: String): Long? {
        var last: Long? = null
        for (packet in natPackets(input).filter { it.delivered }) {
            if (packet.y == last) return last
            last = packet.y
        }
        return null
    }

    /** A packet the NAT received, or one that it [delivered] to restart an idle network. */
    private class NatPacket(
        val y: Long,
        val delivered: Boolean,
    )

    private fun natPackets(input: String) =
        sequence {
            val program = Intcode.parse(input)
            val computers = List(COMPUTERS) { address -> Intcode(program).also { it.input.add(address.toLong()) } }
            var stored: Pair<Long, Long>? = null
            while (true) {
                var idle = true
                for (computer in computers) {
                    if (computer.input.isEmpty()) computer.input.add(-1) else idle = false
                    computer.advance()
                    for ((address, x, y) in computer.takeOutput().chunked(3)) {
                        idle = false
                        if (address.toInt() == NAT) {
                            stored = x to y
                            yield(NatPacket(y, delivered = false))
                        } else {
                            computers[address.toInt()].input.addAll(listOf(x, y))
                        }
                    }
                }
                val packet = stored
                if (idle && packet != null) {
                    computers[0].input.addAll(packet.toList())
                    yield(NatPacket(packet.second, delivered = true))
                }
            }
        }
}
