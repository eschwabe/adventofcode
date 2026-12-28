namespace Advent.Days;

/// <summary>
/// Day 21: Fractal Art
/// <para>
/// Every rotation and flip of each rule goes in a lookup table, so each square needs one lookup.
/// </para>
/// </summary>
public static class Day21
{
    private static readonly string[] Start = [".#.", "..#", "###"];

    public static int Part1(string input) => PixelsAfter(input, 5);

    public static int Part2(string input) => PixelsAfter(input, 18);

    public static int PixelsAfter(string input, int iterations)
    {
        var rules = Parse(input);
        var image = Start;
        for (var i = 0; i < iterations; i++)
        {
            image = Enhance(image, rules);
        }
        return image.Sum(row => row.Count(pixel => pixel == '#'));
    }

    private static string[] Enhance(string[] image, Dictionary<string, string[]> rules)
    {
        var size = image.Length % 2 == 0 ? 2 : 3;
        return [.. image.Chunk(size).SelectMany(rows =>
        {
            var squares = Enumerable.Range(0, image.Length / size)
                .Select(i => rules[string.Join('/', rows.Select(row => row.Substring(i * size, size)))])
                .ToArray();
            return Enumerable.Range(0, size + 1).Select(y => string.Concat(squares.Select(square => square[y])));
        })];
    }

    private static Dictionary<string, string[]> Parse(string input)
    {
        var rules = new Dictionary<string, string[]>();
        foreach (var line in Input.Lines(input))
        {
            var sides = line.Split(" => ");
            var output = sides[1].Split('/');
            foreach (var pattern in Orientations(sides[0].Split('/')))
            {
                rules[string.Join('/', pattern)] = output;
            }
        }
        return rules;
    }

    private static IEnumerable<string[]> Orientations(string[] pattern)
    {
        for (var turn = 0; turn < 4; turn++)
        {
            yield return pattern;
            yield return [.. pattern.Reverse()];
            pattern = Rotate(pattern);
        }
    }

    private static string[] Rotate(string[] pattern) =>
        [.. pattern.Select((_, x) => string.Concat(pattern.Reverse().Select(row => row[x])))];
}
