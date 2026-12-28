namespace Advent.Days;

/// <summary>
/// Day 22: Sporifica Virus
/// <para>
/// Part 2 moves nodes one state at a time through clean, weakened, infected and flagged.
/// Part 1 is the same with steps of two, so it only ever sees clean and infected.
/// </para>
/// </summary>
public static class Day22
{
    private enum Node
    {
        Clean,
        Weakened,
        Infected,
        Flagged,
    }

    public static int Part1(string input) => Infections(input, 10_000, 2);

    public static int Part2(string input) => Infections(input, 10_000_000, 1);

    /// <summary>Count the bursts that infect a node, when each visit moves it on by the given number of states.</summary>
    public static int Infections(string input, int bursts, int statesPerVisit)
    {
        var map = Input.Lines(input);
        var nodes = Parse(map);
        var position = new Point(map[0].Length / 2, map.Length / 2);
        var direction = Point.Up;
        var infections = 0;
        for (var burst = 0; burst < bursts; burst++)
        {
            var node = nodes.GetValueOrDefault(position);
            direction = node switch
            {
                Node.Clean => direction.Left90,
                Node.Weakened => direction,
                Node.Infected => direction.Right90,
                _ => -direction,
            };
            var next = (Node)(((int)node + statesPerVisit) % 4);
            if (next == Node.Infected)
            {
                infections++;
            }
            nodes[position] = next;
            position += direction;
        }
        return infections;
    }

    private static Dictionary<Point, Node> Parse(string[] map)
    {
        var nodes = new Dictionary<Point, Node>();
        foreach (var (y, row) in map.Index())
        {
            foreach (var (x, node) in row.Index())
            {
                nodes[new Point(x, y)] = node == '#' ? Node.Infected : Node.Clean;
            }
        }
        return nodes;
    }
}
