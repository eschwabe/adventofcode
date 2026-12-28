namespace Advent.Tests;

/// <summary>Checks solutions against the puzzles' own examples, which the build copies next to the tests.</summary>
public static class Examples
{
    public static string Read(string name) => File.ReadAllText(Path.Combine(AppContext.BaseDirectory, "examples", name));

    /// <summary>Check a part against an example file that holds one puzzle input.</summary>
    public static void Check<T>(string name, T expected, Func<string, T> solve) => Assert.Equal(expected, solve(Read(name)));

    /// <summary>Check a part against an example file where each line is an input, a space and its answer.</summary>
    public static void CheckLines<T>(string name, Func<string, T> solve)
    {
        foreach (var line in Input.Lines(Read(name)))
        {
            var separator = line.LastIndexOf(' ');
            Assert.Equal((line, line[(separator + 1)..]), (line, solve(line[..separator])?.ToString()));
        }
    }
}
