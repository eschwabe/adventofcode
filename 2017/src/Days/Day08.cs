namespace Advent.Days;

/// <summary>
/// Day 8: I Heard You Like Registers
/// <para>
/// One run gives the largest value at the end and the largest at any time.
/// </para>
/// </summary>
public static class Day08
{
    public static int Part1(string input) => Run(input).Final;

    public static int Part2(string input) => Run(input).Highest;

    private static (int Final, int Highest) Run(string input)
    {
        var registers = new Dictionary<string, int>();
        var highest = 0;
        foreach (var words in Input.Lines(input).Select(Input.Words))
        {
            if (words is not [var target, var change, var amount, "if", var tested, var comparison, var limit])
            {
                throw new FormatException($"Bad instruction: {string.Join(' ', words)}");
            }
            var value = registers.GetValueOrDefault(target);
            if (Holds(registers.GetValueOrDefault(tested), comparison, int.Parse(limit)))
            {
                value += change == "inc" ? int.Parse(amount) : -int.Parse(amount);
            }
            registers[target] = value;
            highest = Math.Max(highest, value);
        }
        return (registers.Values.Max(), highest);
    }

    private static bool Holds(int a, string comparison, int b) => comparison switch
    {
        ">" => a > b,
        "<" => a < b,
        ">=" => a >= b,
        "<=" => a <= b,
        "==" => a == b,
        "!=" => a != b,
        _ => throw new FormatException($"Unknown comparison {comparison}"),
    };
}
