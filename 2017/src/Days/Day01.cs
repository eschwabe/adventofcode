namespace Advent.Days;

/// <summary>
/// Day 1: Inverse Captcha
/// <para>
/// Both parts compare each digit with one a fixed distance ahead on the circle.
/// </para>
/// </summary>
public static class Day01
{
    public static int Part1(string input) => SumOfMatches(input.Trim(), 1);

    public static int Part2(string input) => SumOfMatches(input.Trim(), input.Trim().Length / 2);

    private static int SumOfMatches(string digits, int distance) =>
        digits.Where((digit, i) => digit == digits[(i + distance) % digits.Length]).Sum(digit => digit - '0');
}
