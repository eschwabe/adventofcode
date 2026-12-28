using System.Text.RegularExpressions;

namespace Advent;

/// <summary>Finds and splits up puzzle inputs.</summary>
public static partial class Input
{
    /// <summary>A file in the local, gitignored inputs/ directory. Run everything from 2017/.</summary>
    public static string PathTo(string name) => Path.Combine("inputs", name);

    /// <summary>The lines without the trailing newline. Leading and trailing spaces are kept.</summary>
    public static string[] Lines(string input) => input.TrimEnd('\r', '\n').ReplaceLineEndings("\n").Split('\n');

    /// <summary>Every whole number in the text, with its minus sign if it has one.</summary>
    public static int[] Numbers(string text) => [.. NumberPattern().Matches(text).Select(match => int.Parse(match.Value))];

    /// <summary>The words in the text, split on any whitespace.</summary>
    public static string[] Words(string text) => text.Split((char[]?)null, StringSplitOptions.RemoveEmptyEntries);

    [GeneratedRegex(@"-?\d+")]
    private static partial Regex NumberPattern();
}
