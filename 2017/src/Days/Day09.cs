namespace Advent.Days;

/// <summary>
/// Day 9: Stream Processing
/// <para>
/// One pass over the stream, tracking the group depth and whether it is inside garbage.
/// </para>
/// </summary>
public static class Day09
{
    public static int Part1(string input) => Scan(input).Score;

    public static int Part2(string input) => Scan(input).Garbage;

    private static (int Score, int Garbage) Scan(string input)
    {
        var (score, garbage, depth, inGarbage) = (0, 0, 0, false);
        for (var i = 0; i < input.Length; i++)
        {
            switch (input[i])
            {
                case '!' when inGarbage: i++; break;
                case '>' when inGarbage: inGarbage = false; break;
                case var _ when inGarbage: garbage++; break;
                case '<': inGarbage = true; break;
                case '{': score += ++depth; break;
                case '}': depth--; break;
            }
        }
        return (score, garbage);
    }
}
