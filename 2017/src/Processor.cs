namespace Advent;

/// <summary>A register name or a plain number.</summary>
public readonly record struct Operand(int? Register, long Number)
{
    public static Operand Parse(string text) =>
        char.IsAsciiLetterLower(text[0]) ? new(text[0] - 'a', 0) : new(null, long.Parse(text));
}

public readonly record struct Instruction(string Name, Operand X, Operand Y);

/// <summary>
/// The machine that days 18 and 23 share. It runs the arithmetic and jumps, and leaves
/// any other instruction to the day.
/// </summary>
public class Processor(Instruction[] program)
{
    private readonly long[] registers = new long[26];

    public long this[char register]
    {
        get => registers[register - 'a'];
        set => registers[register - 'a'] = value;
    }

    public int Position { get; set; }

    /// <summary>The next instruction, or null once the program has ended.</summary>
    public Instruction? Current =>
        Position >= 0 && Position < program.Length ? program[Position] : null;

    public static Instruction[] Parse(string input) =>
        [.. Input.Lines(input).Select(Input.Words).Select(words =>
            new Instruction(words[0], Operand.Parse(words[1]), words.Length > 2 ? Operand.Parse(words[2]) : default))];

    public long Value(Operand operand) =>
        operand.Register is { } register ? registers[register] : operand.Number;

    public void Store(Operand target, long value) => registers[target.Register!.Value] = value;

    public void Execute(Instruction instruction)
    {
        var (name, target, operand) = instruction;
        var x = Value(target);
        var y = Value(operand);
        switch (name)
        {
            case "set": Store(target, y); break;
            case "add": Store(target, x + y); break;
            case "sub": Store(target, x - y); break;
            case "mul": Store(target, x * y); break;
            case "mod": Store(target, x % y); break;
            case "jgz" when x > 0:
            case "jnz" when x != 0:
                Position += (int)y;
                return;
            case "jgz" or "jnz": break;
            default: throw new ArgumentException($"Unknown instruction {name}");
        }
        Position++;
    }
}
