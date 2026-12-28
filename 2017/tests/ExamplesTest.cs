using Advent.Days;
using static Advent.Tests.Examples;

namespace Advent.Tests;

/// <summary>The puzzles' own examples. Parts without one are covered by the verify command.</summary>
public class ExamplesTest
{
    [Fact]
    public void Day01Examples()
    {
        CheckLines("1-test.txt", Day01.Part1);
        CheckLines("1-2-test.txt", Day01.Part2);
    }

    [Fact]
    public void Day02Examples()
    {
        Check("2-test.txt", 18, Day02.Part1);
        Check("2-2-test.txt", 9, Day02.Part2);
    }

    [Fact]
    public void Day03Examples() => CheckLines("3-test.txt", Day03.Part1);

    [Fact]
    public void Day04Examples()
    {
        Check("4-test.txt", 2, Day04.Part1);
        Check("4-2-test.txt", 3, Day04.Part2);
    }

    [Fact]
    public void Day05Examples()
    {
        Check("5-test.txt", 5, Day05.Part1);
        Check("5-test.txt", 10, Day05.Part2);
    }

    [Fact]
    public void Day06Examples()
    {
        Check("6-test.txt", 5, Day06.Part1);
        Check("6-test.txt", 4, Day06.Part2);
    }

    [Fact]
    public void Day07Examples()
    {
        Check("7-test.txt", "tknk", Day07.Part1);
        Check("7-test.txt", 60, Day07.Part2);
    }

    [Fact]
    public void Day08Examples()
    {
        Check("8-test.txt", 1, Day08.Part1);
        Check("8-test.txt", 10, Day08.Part2);
    }

    [Fact]
    public void Day09Examples()
    {
        CheckLines("9-test.txt", Day09.Part1);
        CheckLines("9-2-test.txt", Day09.Part2);
    }

    [Fact]
    public void Day10Examples()
    {
        Check("10-test.txt", 12, input => Day10.Product(input, 5));
        CheckLines("10-2-test.txt", Day10.Part2);
    }

    [Fact]
    public void Day11Examples() => CheckLines("11-test.txt", Day11.Part1);

    [Fact]
    public void Day12Examples()
    {
        Check("12-test.txt", 6, Day12.Part1);
        Check("12-test.txt", 2, Day12.Part2);
    }

    [Fact]
    public void Day13Examples()
    {
        Check("13-test.txt", 24, Day13.Part1);
        Check("13-test.txt", 10, Day13.Part2);
    }

    [Fact]
    public void Day14Examples()
    {
        Check("14-test.txt", 8108, Day14.Part1);
        Check("14-test.txt", 1242, Day14.Part2);
    }

    [Fact]
    public void Day15Examples()
    {
        Check("15-test.txt", 588, Day15.Part1);
        Check("15-test.txt", 309, Day15.Part2);
    }

    [Fact]
    public void Day16Examples()
    {
        Check("16-test.txt", "baedc", input => Day16.Dance("abcde", input, 1));
        Check("16-test.txt", "ceadb", input => Day16.Dance("abcde", input, 2));
    }

    [Fact]
    public void Day17Examples() => Check("17-test.txt", 638, Day17.Part1);

    [Fact]
    public void Day18Examples()
    {
        Check("18-test.txt", 4, Day18.Part1);
        Check("18-2-test.txt", 3, Day18.Part2);
    }

    [Fact]
    public void Day19Examples()
    {
        Check("19-test.txt", "ABCDEF", Day19.Part1);
        Check("19-test.txt", 38, Day19.Part2);
    }

    [Fact]
    public void Day20Examples()
    {
        Check("20-test.txt", 0, Day20.Part1);
        Check("20-2-test.txt", 1, Day20.Part2);
    }

    [Fact]
    public void Day21Examples() => Check("21-test.txt", 12, input => Day21.PixelsAfter(input, 2));

    [Fact]
    public void Day22Examples()
    {
        Check("22-test.txt", 5, input => Day22.Infections(input, 7, 2));
        Check("22-test.txt", 41, input => Day22.Infections(input, 70, 2));
        Check("22-test.txt", 5587, Day22.Part1);
        Check("22-test.txt", 26, input => Day22.Infections(input, 100, 1));
        Check("22-test.txt", 2_511_944, Day22.Part2);
    }

    [Fact]
    public void Day24Examples()
    {
        Check("24-test.txt", 31, Day24.Part1);
        Check("24-test.txt", 19, Day24.Part2);
    }

    [Fact]
    public void Day25Examples() => Check("25-test.txt", 3, Day25.Part1);
}
