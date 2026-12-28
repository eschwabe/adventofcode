namespace Advent.Days;

/// <summary>
/// Day 23: Coprocessor Conflagration
/// <para>
/// The program is a very slow count of the numbers from b to c that are not prime. Part 2 runs
/// only its setup, then does the count directly. This relies on the shape of the input: the setup
/// ends at the first "set f 1", and the second to last instruction moves b on to the next number.
/// </para>
/// </summary>
public static class Day23
{
    public static int Part1(string input)
    {
        var processor = new Processor(Processor.Parse(input));
        var multiplications = 0;
        while (processor.Current is { } instruction)
        {
            if (instruction.Name == "mul")
            {
                multiplications++;
            }
            processor.Execute(instruction);
        }
        return multiplications;
    }

    public static int Part2(string input)
    {
        var program = Processor.Parse(input);
        var processor = new Processor(program) { ['a'] = 1 };
        var setupEnd = new Instruction("set", Operand.Parse("f"), Operand.Parse("1"));
        while (processor.Current is { } instruction && instruction != setupEnd)
        {
            processor.Execute(instruction);
        }
        var step = -program[^2].Y.Number;
        var composites = 0;
        for (var number = processor['b']; number <= processor['c']; number += step)
        {
            if (!IsPrime(number))
            {
                composites++;
            }
        }
        return composites;
    }

    private static bool IsPrime(long number)
    {
        for (var divisor = 2; divisor * divisor <= number; divisor++)
        {
            if (number % divisor == 0)
            {
                return false;
            }
        }
        return number > 1;
    }
}
