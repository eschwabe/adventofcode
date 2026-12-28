using System.Diagnostics;
using Advent.Days;

namespace Advent;

public static class Program
{
    private const string Usage = "Usage: advent <day> <part> [input_file]\n       advent verify";

    public static int Main(string[] args)
    {
        var error = args switch
        {
            ["verify"] => Verify(),
            [var day, var part] => Run(day, part, null),
            [var day, var part, var file] => Run(day, part, file),
            _ => Usage,
        };
        if (error is null)
        {
            return 0;
        }
        Console.Error.WriteLine(error);
        return 1;
    }

    /// <summary>Solve one part and print the answer. Returns an error message, or null on success.</summary>
    private static string? Run(string day, string part, string? file)
    {
        if (!int.TryParse(day, out var dayNumber) || !int.TryParse(part, out var partNumber))
        {
            return Usage;
        }
        if (DayTable.Days.ElementAtOrDefault(dayNumber - 1) is not { } parts)
        {
            return $"There is no day {day}";
        }
        if (parts.ElementAtOrDefault(partNumber - 1) is not { } solve)
        {
            return $"Day {day} has no part {part} to solve";
        }
        var path = file ?? Input.PathTo($"{dayNumber}.txt");
        if (!File.Exists(path))
        {
            return $"Error: {path} not found";
        }
        if (solve(File.ReadAllText(path)) is not { } answer)
        {
            return $"Day {day} Part {part}: no answer found";
        }
        Console.WriteLine($"Day {day} Part {part}: {answer}");
        return null;
    }

    /// <summary>
    /// Run every day against its real input and compare with the accepted answers.
    /// Returns an error message if any result is wrong or missing.
    /// </summary>
    private static string? Verify()
    {
        var problems = 0;
        foreach (var (dayIndex, parts) in DayTable.Days.Index())
        {
            var day = dayIndex + 1;
            var inputPath = Input.PathTo($"{day}.txt");
            var answersPath = Input.PathTo($"{day}-answers.txt");
            var input = File.Exists(inputPath) ? File.ReadAllText(inputPath) : null;
            var answers = File.Exists(answersPath) ? File.ReadAllLines(answersPath) : [];
            foreach (var (partIndex, solve) in parts.Index())
            {
                var timer = Stopwatch.StartNew();
                var actual = input is null ? null : solve(input)?.ToString();
                var elapsed = timer.ElapsedMilliseconds;
                var expected = answers.ElementAtOrDefault(partIndex);
                var status =
                    input is null ? "MISSING input"
                    : actual is null ? "MISSING solution"
                    : string.IsNullOrEmpty(expected) ? $"MISSING accepted answer (got {actual})"
                    : actual == expected ? "pass"
                    : $"FAIL: got {actual}, expected {expected}";
                if (status != "pass")
                {
                    problems++;
                }
                Console.WriteLine($"Day {day,2} Part {partIndex + 1}: {status} [{elapsed}ms]");
            }
        }
        return problems == 0 ? null : $"{problems} part(s) not verified";
    }
}
