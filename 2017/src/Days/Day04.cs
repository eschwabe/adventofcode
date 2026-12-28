namespace Advent.Days;

/// <summary>
/// Day 4: High-Entropy Passphrases
/// <para>
/// Words are anagrams when their sorted letters are the same.
/// </para>
/// </summary>
public static class Day04
{
    public static int Part1(string input) => CountUnique(input, word => word);

    public static int Part2(string input) => CountUnique(input, word => string.Concat(word.Order()));

    /// <summary>Count the passphrases where no two words have the same key.</summary>
    private static int CountUnique(string input, Func<string, string> key) =>
        Input.Lines(input).Select(Input.Words).Count(words => words.DistinctBy(key).Count() == words.Length);
}
