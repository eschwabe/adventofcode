namespace Advent.Days;

/// <summary>
/// Day 14: Disk Defragmentation
/// <para>
/// The knot hashes from day 10 give the grid, and part 2 flood fills its regions.
/// </para>
/// </summary>
public static class Day14
{
    private const int Size = 128;

    public static int Part1(string input) => UsedSquares(input).Count;

    public static int Part2(string input)
    {
        var unvisited = UsedSquares(input);
        var regions = 0;
        while (unvisited.Count > 0)
        {
            RemoveRegion(unvisited, unvisited.First());
            regions++;
        }
        return regions;
    }

    private static void RemoveRegion(HashSet<Point> squares, Point start)
    {
        var stack = new Stack<Point>([start]);
        while (stack.TryPop(out var square))
        {
            if (squares.Remove(square))
            {
                stack.Push(square + Point.Up);
                stack.Push(square + Point.Down);
                stack.Push(square + Point.Right);
                stack.Push(square + -Point.Right);
            }
        }
    }

    private static HashSet<Point> UsedSquares(string input)
    {
        var key = input.Trim();
        var used = new HashSet<Point>();
        for (var y = 0; y < Size; y++)
        {
            var hash = KnotHash.Compute($"{key}-{y}");
            for (var x = 0; x < Size; x++)
            {
                // The highest bit of each byte comes first.
                if ((hash[x / 8] >> (7 - x % 8) & 1) == 1)
                {
                    used.Add(new Point(x, y));
                }
            }
        }
        return used;
    }
}
