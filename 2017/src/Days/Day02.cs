namespace Advent.Days;

/// <summary>
/// Day 2: Corruption Checksum
/// <para>
/// Part 2 adds up the quotient of the one pair in each row that divides evenly.
/// </para>
/// </summary>
public static class Day02
{
    public static int Part1(string input) => Rows(input).Sum(row => row.Max() - row.Min());

    public static int Part2(string input) => Rows(input).Sum(EvenQuotient);

    private static int EvenQuotient(int[] row) =>
        (from a in row
         from b in row
         where a > b && a % b == 0
         select a / b).Single();

    private static IEnumerable<int[]> Rows(string input) => Input.Lines(input).Select(Input.Numbers);
}
