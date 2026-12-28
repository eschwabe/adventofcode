namespace Advent.Days;

/// <summary>
/// Day 10: Knot Hash
/// <para>
/// Reversing a span of the ring is a series of swaps. See <see cref="KnotHash"/>.
/// </para>
/// </summary>
public static class Day10
{
    public static int Part1(string input) => Product(input, 256);

    public static string Part2(string input) => Convert.ToHexStringLower(KnotHash.Compute(input.Trim()));

    /// <summary>The first two numbers multiplied after one round on a ring of the given size.</summary>
    public static int Product(string input, int size)
    {
        var ring = KnotHash.Tie(Input.Numbers(input), size, 1);
        return ring[0] * ring[1];
    }
}
