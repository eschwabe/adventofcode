namespace Advent.Days;

/// <summary>
/// Day 12: Digital Plumber
/// <para>
/// Follow the pipes from each program that has no group yet.
/// </para>
/// </summary>
public static class Day12
{
    public static int Part1(string input) => Group(Parse(input), 0).Count;

    public static int Part2(string input)
    {
        var pipes = Parse(input);
        var seen = new HashSet<int>();
        var groups = 0;
        foreach (var program in pipes.Keys)
        {
            if (!seen.Contains(program))
            {
                seen.UnionWith(Group(pipes, program));
                groups++;
            }
        }
        return groups;
    }

    /// <summary>Every program that can be reached from the given one, including itself.</summary>
    private static HashSet<int> Group(Dictionary<int, int[]> pipes, int start)
    {
        var group = new HashSet<int> { start };
        var queue = new Queue<int>(group);
        while (queue.TryDequeue(out var program))
        {
            foreach (var next in pipes[program].Where(group.Add))
            {
                queue.Enqueue(next);
            }
        }
        return group;
    }

    private static Dictionary<int, int[]> Parse(string input) =>
        Input.Lines(input).Select(Input.Numbers).ToDictionary(numbers => numbers[0], numbers => numbers[1..]);
}
