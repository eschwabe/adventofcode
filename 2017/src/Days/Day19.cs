namespace Advent.Days;

/// <summary>
/// Day 19: A Series of Tubes
/// <para>
/// The path only turns at a +, where it goes whichever way isn't blank. It ends at the first blank.
/// </para>
/// </summary>
public static class Day19
{
    public static string Part1(string input) => string.Concat(Follow(input).Where(char.IsAsciiLetterUpper));

    public static int Part2(string input) => Follow(input).Count();

    /// <summary>Every character on the path, in order.</summary>
    private static IEnumerable<char> Follow(string input)
    {
        var diagram = Input.Lines(input);
        var position = new Point(diagram[0].IndexOf('|'), 0);
        var direction = Point.Down;
        while (At(diagram, position) is var current and not ' ')
        {
            yield return current;
            if (current == '+')
            {
                direction = At(diagram, position + direction.Left90) != ' ' ? direction.Left90 : direction.Right90;
            }
            position += direction;
        }
    }

    private static char At(string[] diagram, Point position) =>
        position.Y >= 0 && position.Y < diagram.Length && position.X >= 0 && position.X < diagram[position.Y].Length
            ? diagram[position.Y][position.X]
            : ' ';
}
