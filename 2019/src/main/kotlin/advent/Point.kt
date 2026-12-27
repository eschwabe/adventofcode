package advent

/** A grid position or step, with y growing downwards. */
data class Point(
    val x: Int,
    val y: Int,
) {
    operator fun plus(other: Point) = Point(x + other.x, y + other.y)

    fun turnLeft() = Point(y, -x)

    fun turnRight() = Point(-y, x)

    fun neighbours() = DIRECTIONS.map { this + it }

    companion object {
        val UP = Point(0, -1)
        val DOWN = Point(0, 1)
        val LEFT = Point(-1, 0)
        val RIGHT = Point(1, 0)
        val DIRECTIONS = listOf(UP, DOWN, LEFT, RIGHT)
    }
}
