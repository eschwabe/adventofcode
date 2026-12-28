namespace Advent.Days;

/// <summary>
/// Day 3: Spiral Memory
/// <para>
/// Both parts walk the spiral, whose sides have lengths 1, 1, 2, 2, 3, 3 and so on.
/// </para>
/// </summary>
public static class Day03
{
    public static int Part1(string input)
    {
        var square = Spiral().ElementAt(int.Parse(input) - 1);
        return Math.Abs(square.X) + Math.Abs(square.Y);
    }

    public static int Part2(string input)
    {
        var target = int.Parse(input);
        var values = new Dictionary<Point, int>();
        foreach (var square in Spiral())
        {
            var value = values.Count == 0 ? 1 : Neighbors(square).Sum(neighbor => values.GetValueOrDefault(neighbor));
            if (value > target)
            {
                return value;
            }
            values[square] = value;
        }
        throw new InvalidOperationException("The spiral never ends");
    }

    private static IEnumerable<Point> Spiral()
    {
        var square = new Point(0, 0);
        var direction = Point.Right;
        for (var side = 2; ; side++)
        {
            for (var step = 0; step < side / 2; step++)
            {
                yield return square;
                square += direction;
            }
            direction = direction.Left90;
        }
    }

    private static IEnumerable<Point> Neighbors(Point square) =>
        from dx in Enumerable.Range(-1, 3)
        from dy in Enumerable.Range(-1, 3)
        where (dx, dy) != (0, 0)
        select square + new Point(dx, dy);
}
