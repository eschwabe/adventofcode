namespace Advent.Days;

/// <summary>
/// Day 16: Permutation Promenade
/// <para>
/// The line returns to its starting order after a short cycle, so most of the billion dances can be skipped.
/// </para>
/// </summary>
public static class Day16
{
    private const string Programs = "abcdefghijklmnop";

    public static string Part1(string input) => Dance(Programs, input, 1);

    public static string Part2(string input) => Dance(Programs, input, 1_000_000_000);

    public static string Dance(string programs, string input, int times)
    {
        var moves = input.Trim().Split(',');
        var orders = new List<string> { programs };
        while (orders.Count <= times)
        {
            var next = DanceOnce(orders[^1], moves);
            if (next == programs)
            {
                return orders[times % orders.Count];
            }
            orders.Add(next);
        }
        return orders[times];
    }

    private static string DanceOnce(string programs, string[] moves)
    {
        var line = programs.ToCharArray();
        foreach (var move in moves)
        {
            var names = move[1..].Split('/');
            switch (move[0])
            {
                case 's':
                    var size = int.Parse(names[0]);
                    line = [.. line[^size..], .. line[..^size]];
                    break;
                case 'x':
                    Swap(line, int.Parse(names[0]), int.Parse(names[1]));
                    break;
                case 'p':
                    Swap(line, Array.IndexOf(line, names[0][0]), Array.IndexOf(line, names[1][0]));
                    break;
                default:
                    throw new FormatException($"Unknown move {move}");
            }
        }
        return new string(line);
    }

    private static void Swap(char[] line, int a, int b) => (line[a], line[b]) = (line[b], line[a]);
}
