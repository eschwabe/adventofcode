namespace Advent.Days;

/// <summary>
/// Day 24: Electromagnetic Moat
/// <para>
/// There are few enough bridges to try them all. The parts differ only in how they rank them.
/// </para>
/// </summary>
public static class Day24
{
    public static int Part1(string input) => Bridges(input).Max(bridge => bridge.Strength);

    public static int Part2(string input) => Bridges(input).Max().Strength;

    /// <summary>Every bridge that starts at port 0. Comparing them puts length before strength.</summary>
    private static IEnumerable<(int Length, int Strength)> Bridges(string input)
    {
        var components = Input.Lines(input).Select(Input.Numbers).ToArray();
        return Extend(components, new bool[components.Length], 0, (0, 0));
    }

    private static IEnumerable<(int Length, int Strength)> Extend(
        int[][] components, bool[] used, int port, (int Length, int Strength) bridge)
    {
        yield return bridge;
        for (var i = 0; i < components.Length; i++)
        {
            var (a, b) = (components[i][0], components[i][1]);
            if (used[i] || (a != port && b != port))
            {
                continue;
            }
            used[i] = true;
            var longer = (bridge.Length + 1, bridge.Strength + a + b);
            foreach (var extended in Extend(components, used, a == port ? b : a, longer))
            {
                yield return extended;
            }
            used[i] = false;
        }
    }
}
