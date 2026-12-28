namespace Advent.Days;

/// <summary>
/// Day 13: Packet Scanners
/// <para>
/// A scanner is back at the top every 2 * (range - 1) picoseconds.
/// </para>
/// </summary>
public static class Day13
{
    public static int Part1(string input) =>
        Parse(input).Where(layer => layer.Catches(0)).Sum(layer => layer.Depth * layer.Range);

    public static int Part2(string input)
    {
        // Short periods catch the most packets, so checking them first rules out a delay sooner.
        var layers = Parse(input).OrderBy(layer => layer.Period).ToArray();
        var delay = 0;
        while (Array.Exists(layers, layer => layer.Catches(delay)))
        {
            delay++;
        }
        return delay;
    }

    private static IEnumerable<Layer> Parse(string input) =>
        Input.Lines(input).Select(Input.Numbers).Select(numbers => new Layer(numbers[0], numbers[1]));

    private readonly record struct Layer(int Depth, int Range)
    {
        public int Period { get; } = Math.Max(1, 2 * (Range - 1));

        public bool Catches(int delay) => (delay + Depth) % Period == 0;
    }
}
