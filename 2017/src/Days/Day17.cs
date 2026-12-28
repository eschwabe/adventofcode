namespace Advent.Days;

/// <summary>
/// Day 17: Spinlock
/// <para>
/// Nothing is ever inserted before the 0, so part 2 needs no buffer, only the last value
/// inserted at position 1.
/// </para>
/// </summary>
public static class Day17
{
    public static int Part1(string input)
    {
        var steps = int.Parse(input);
        var buffer = new List<int> { 0 };
        var position = 0;
        for (var value = 1; value <= 2017; value++)
        {
            position = (position + steps) % buffer.Count + 1;
            buffer.Insert(position, value);
        }
        return buffer[(position + 1) % buffer.Count];
    }

    public static int Part2(string input)
    {
        var steps = int.Parse(input);
        var position = 0;
        var afterZero = 0;
        for (var value = 1; value <= 50_000_000; value++)
        {
            position = (position + steps) % value + 1;
            if (position == 1)
            {
                afterZero = value;
            }
        }
        return afterZero;
    }
}
