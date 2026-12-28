namespace Advent.Days;

/// <summary>
/// Day 18: Duet
/// <para>
/// In part 2 each program runs until it has to wait. Both are stuck once neither has anything
/// left to receive.
/// </para>
/// </summary>
public static class Day18
{
    public static long? Part1(string input)
    {
        var processor = new Processor(Processor.Parse(input));
        long? sound = null;
        while (processor.Current is { } instruction)
        {
            switch (instruction.Name)
            {
                case "snd":
                    sound = processor.Value(instruction.X);
                    processor.Position++;
                    break;
                case "rcv" when processor.Value(instruction.X) != 0:
                    return sound;
                case "rcv":
                    processor.Position++;
                    break;
                default:
                    processor.Execute(instruction);
                    break;
            }
        }
        return null;
    }

    public static int Part2(string input)
    {
        var program = Processor.Parse(input);
        var first = new Processor(program) { ['p'] = 0 };
        var second = new Processor(program) { ['p'] = 1 };
        var toFirst = new Queue<long>();
        var toSecond = new Queue<long>();
        var sentBySecond = 0;
        do
        {
            RunUntilWaiting(first, toFirst, toSecond);
            sentBySecond += RunUntilWaiting(second, toSecond, toFirst);
        }
        while (toFirst.Count > 0 && first.Current is not null);
        return sentBySecond;
    }

    /// <summary>Run until the program ends or has nothing to receive. Returns how many values it sent.</summary>
    private static int RunUntilWaiting(Processor processor, Queue<long> incoming, Queue<long> outgoing)
    {
        var sent = 0;
        while (processor.Current is { } instruction)
        {
            switch (instruction.Name)
            {
                case "snd":
                    outgoing.Enqueue(processor.Value(instruction.X));
                    sent++;
                    processor.Position++;
                    break;
                case "rcv":
                    if (!incoming.TryDequeue(out var value))
                    {
                        return sent;
                    }
                    processor.Store(instruction.X, value);
                    processor.Position++;
                    break;
                default:
                    processor.Execute(instruction);
                    break;
            }
        }
        return sent;
    }
}
