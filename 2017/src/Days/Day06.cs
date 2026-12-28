namespace Advent.Days;

/// <summary>
/// Day 6: Memory Reallocation
/// <para>
/// Remembering the cycle in which each layout first appeared gives both answers.
/// </para>
/// </summary>
public static class Day06
{
    public static int Part1(string input) => FindLoop(input).Cycles;

    public static int Part2(string input) => FindLoop(input).Length;

    /// <summary>The number of cycles until a layout repeats, and how long ago it was first seen.</summary>
    private static (int Cycles, int Length) FindLoop(string input)
    {
        var banks = Input.Numbers(input);
        var seen = new Dictionary<string, int>();
        for (var cycle = 0; ; cycle++)
        {
            var layout = string.Join(' ', banks);
            if (!seen.TryAdd(layout, cycle))
            {
                return (cycle, cycle - seen[layout]);
            }
            Redistribute(banks);
        }
    }

    private static void Redistribute(int[] banks)
    {
        var bank = Array.IndexOf(banks, banks.Max());
        var blocks = banks[bank];
        banks[bank] = 0;
        for (; blocks > 0; blocks--)
        {
            bank = (bank + 1) % banks.Length;
            banks[bank]++;
        }
    }
}
