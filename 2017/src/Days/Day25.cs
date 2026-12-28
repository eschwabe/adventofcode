namespace Advent.Days;

/// <summary>
/// Day 25: The Halting Problem
/// <para>
/// The blueprint always has the same shape, so its rules can be read from fixed lines.
/// </para>
/// </summary>
public static class Day25
{
    /// <summary>Lines from the start of one state to the next, counting the blank line.</summary>
    private const int StateLines = 10;

    public static int Part1(string input)
    {
        var lines = Input.Lines(input);
        var state = LastWord(lines[0])[0] - 'A';
        var steps = Input.Numbers(lines[1]).Single();
        var rules = lines.Skip(3).Chunk(StateLines).Select(block => new[] { ParseRule(block, 2), ParseRule(block, 6) }).ToArray();

        // The cursor can't get further from the middle than the number of steps.
        var tape = new byte[2 * steps + 1];
        var cursor = steps;
        for (var step = 0; step < steps; step++)
        {
            var rule = rules[state][tape[cursor]];
            tape[cursor] = rule.Write;
            cursor += rule.Move;
            state = rule.Next;
        }
        return tape.Count(value => value == 1);
    }

    private static Rule ParseRule(string[] block, int line) =>
        new(
            byte.Parse(LastWord(block[line])),
            LastWord(block[line + 1]) == "right" ? 1 : -1,
            LastWord(block[line + 2])[0] - 'A');

    private static string LastWord(string line) => Input.Words(line)[^1].TrimEnd('.', ':');

    private readonly record struct Rule(byte Write, int Move, int Next);
}
