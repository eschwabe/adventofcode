namespace Advent.Days;

/// <summary>
/// Day 5: A Maze of Twisty Trampolines, All Alike
/// <para>
/// A direct simulation. Part 2 lowers offsets of three or more instead of raising them.
/// </para>
/// </summary>
public static class Day05
{
    public static int Part1(string input) => StepsToExit(Input.Numbers(input), _ => 1);

    public static int Part2(string input) => StepsToExit(Input.Numbers(input), offset => offset >= 3 ? -1 : 1);

    private static int StepsToExit(int[] offsets, Func<int, int> change)
    {
        var steps = 0;
        for (var position = 0; position >= 0 && position < offsets.Length; steps++)
        {
            var offset = offsets[position];
            offsets[position] += change(offset);
            position += offset;
        }
        return steps;
    }
}
