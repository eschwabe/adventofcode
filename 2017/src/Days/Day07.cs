namespace Advent.Days;

/// <summary>
/// Day 7: Recursive Circus
/// <para>
/// The wrong weight belongs to the highest program whose disc is balanced but whose own tower
/// doesn't match its neighbors. This assumes there are at least three towers on that disc.
/// </para>
/// </summary>
public static class Day07
{
    public static string Part1(string input) => Bottom(Parse(input));

    public static int? Part2(string input)
    {
        var programs = Parse(input);
        return CorrectedWeight(programs, Bottom(programs));
    }

    private static string Bottom(Dictionary<string, Disc> programs) =>
        programs.Keys.Except(programs.Values.SelectMany(program => program.Above)).Single();

    /// <summary>The weight that would balance the tower on this program, or null if it is balanced.</summary>
    private static int? CorrectedWeight(Dictionary<string, Disc> programs, string name)
    {
        var above = programs[name].Above;
        foreach (var program in above)
        {
            if (CorrectedWeight(programs, program) is { } corrected)
            {
                return corrected;
            }
        }
        var byTotal = above.GroupBy(program => TotalWeight(programs, program)).OrderBy(group => group.Count()).ToList();
        return byTotal is [var odd, var others]
            ? programs[odd.Single()].Weight + others.Key - odd.Key
            : null;
    }

    private static int TotalWeight(Dictionary<string, Disc> programs, string name) =>
        programs[name].Weight + programs[name].Above.Sum(program => TotalWeight(programs, program));

    private static Dictionary<string, Disc> Parse(string input) =>
        Input.Lines(input)
            .Select(line => line.Split([' ', '(', ')', ',', '-', '>'], StringSplitOptions.RemoveEmptyEntries))
            .ToDictionary(words => words[0], words => new Disc(int.Parse(words[1]), words[2..]));

    private sealed record Disc(int Weight, string[] Above);
}
