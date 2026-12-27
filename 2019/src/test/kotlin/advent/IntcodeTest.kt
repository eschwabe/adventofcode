package advent

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class IntcodeTest {
    @Test
    fun comparesAndJumps() {
        // Prints whether the input is below 10, using immediate and relative parameters.
        val program = "109,20,203,0,1207,0,10,1,4,1,99"
        assertEquals(listOf(1L), Intcode.load(program).run(9))
        assertEquals(listOf(0L), Intcode.load(program).run(10))
    }

    @Test
    fun handlesLargeNumbersAndDistantMemory() {
        assertEquals(listOf(1L shl 40), Intcode.load("1102,1048576,1048576,5000,4,5000,99").run())
    }

    @Test
    fun copiesArePausedIndependently() {
        val original = Intcode.load("3,100,3,101,1,100,101,102,4,102,99")
        original.run(2)
        val copy = original.copy()
        assertEquals(5L, copy.run(3).last())
        assertTrue(copy.halted)
        assertFalse(original.halted)
        assertEquals(9L, original.run(7).last())
    }

    @Test
    fun stopsAfterTheStepLimit() {
        assertFalse(Intcode.load("1105,1,0").advance(maxSteps = 100))
    }
}
