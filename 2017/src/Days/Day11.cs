namespace Advent.Days;

/// <summary>
/// Day 11: Hex Ed
/// <para>
/// In axial coordinates, the distance to a hex is the largest of |q|, |r| and |q + r|:
/// https://www.redblobgames.com/grids/hexagons/
/// </para>
/// </summary>
public static class Day11
{
    public static int Part1(string input) => Distances(input).Last();

    public static int Part2(string input) => Distances(input).Max();

    /// <summary>The distance from the start after each step.</summary>
    private static IEnumerable<int> Distances(string input)
    {
        var (q, r) = (0, 0);
        foreach (var step in input.Trim().Split(','))
        {
            var (dq, dr) = step switch
            {
                "n" => (0, -1),
                "ne" => (1, -1),
                "se" => (1, 0),
                "s" => (0, 1),
                "sw" => (-1, 1),
                "nw" => (-1, 0),
                _ => throw new FormatException($"Unknown direction {step}"),
            };
            q += dq;
            r += dr;
            yield return Math.Max(Math.Abs(q + r), Math.Max(Math.Abs(q), Math.Abs(r)));
        }
    }
}
