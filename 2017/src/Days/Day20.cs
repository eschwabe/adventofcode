namespace Advent.Days;

/// <summary>
/// Day 20: Particle Swarm
/// <para>
/// Acceleration decides where particles end up, so both parts look far enough ahead for it to
/// take over. How far that is comes from the size of the numbers in the input, not from the puzzle.
/// </para>
/// </summary>
public static class Day20
{
    private const long LongTerm = 1_000_000;
    private const int CollisionTicks = 1_000;

    public static int Part1(string input) =>
        Parse(input).Index().MinBy(particle => particle.Item.DistanceAfter(LongTerm)).Index;

    public static int Part2(string input)
    {
        var particles = Parse(input);
        for (var tick = 1; tick <= CollisionTicks; tick++)
        {
            particles = [.. particles
                .GroupBy(particle => particle.PositionAfter(tick))
                .Where(group => group.Count() == 1)
                .Select(group => group.Single())];
        }
        return particles.Count;
    }

    private static List<Particle> Parse(string input) =>
        [.. Input.Lines(input).Select(Input.Numbers).Select(numbers => new Particle(numbers))];

    /// <summary>Position, velocity and acceleration, with three numbers each.</summary>
    private sealed record Particle(int[] Numbers)
    {
        public (long X, long Y, long Z) PositionAfter(long ticks) =>
            (AxisAfter(0, ticks), AxisAfter(1, ticks), AxisAfter(2, ticks));

        public long DistanceAfter(long ticks)
        {
            var (x, y, z) = PositionAfter(ticks);
            return Math.Abs(x) + Math.Abs(y) + Math.Abs(z);
        }

        /// <summary>Velocity grows before each move, so acceleration counts 1 + 2 + ... + ticks times.</summary>
        private long AxisAfter(int axis, long ticks) =>
            Numbers[axis] + Numbers[axis + 3] * ticks + Numbers[axis + 6] * (ticks * (ticks + 1) / 2);
    }
}
