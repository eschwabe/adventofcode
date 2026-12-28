namespace Advent.Days;

/// <summary>
/// Day 15: Dueling Generators
/// <para>
/// A direct simulation. In part 2 each generator skips values that are not a multiple of 4 or 8.
/// </para>
/// </summary>
public static class Day15
{
    public static int Part1(string input) => CountMatches(input, 40_000_000, 1, 1);

    public static int Part2(string input) => CountMatches(input, 5_000_000, 4, 8);

    private static int CountMatches(string input, int pairs, int multipleA, int multipleB)
    {
        var numbers = Input.Numbers(input);
        var (a, b) = ((long)numbers[0], (long)numbers[1]);
        var matches = 0;
        for (var i = 0; i < pairs; i++)
        {
            a = Next(a, 16807, multipleA);
            b = Next(b, 48271, multipleB);
            if ((a & 0xFFFF) == (b & 0xFFFF))
            {
                matches++;
            }
        }
        return matches;
    }

    private static long Next(long value, int factor, int multiple)
    {
        do
        {
            value = value * factor % int.MaxValue;
        }
        while (value % multiple != 0);
        return value;
    }
}
