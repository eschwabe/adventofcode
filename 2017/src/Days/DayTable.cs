namespace Advent.Days;

/// <summary>Solves one part, or returns null if it finds no answer.</summary>
public delegate object? Solver(string input);

/// <summary>The parts of each day; day N is at index N - 1. Day 25 has only one part to solve.</summary>
public static class DayTable
{
    public static readonly Solver[][] Days =
    [
        Parts(Day01.Part1, Day01.Part2),
        Parts(Day02.Part1, Day02.Part2),
        Parts(Day03.Part1, Day03.Part2),
        Parts(Day04.Part1, Day04.Part2),
        Parts(Day05.Part1, Day05.Part2),
        Parts(Day06.Part1, Day06.Part2),
        Parts(Day07.Part1, Day07.Part2),
        Parts(Day08.Part1, Day08.Part2),
        Parts(Day09.Part1, Day09.Part2),
        Parts(Day10.Part1, Day10.Part2),
        Parts(Day11.Part1, Day11.Part2),
        Parts(Day12.Part1, Day12.Part2),
        Parts(Day13.Part1, Day13.Part2),
        Parts(Day14.Part1, Day14.Part2),
        Parts(Day15.Part1, Day15.Part2),
        Parts(Day16.Part1, Day16.Part2),
        Parts(Day17.Part1, Day17.Part2),
        Parts(Day18.Part1, Day18.Part2),
        Parts(Day19.Part1, Day19.Part2),
        Parts(Day20.Part1, Day20.Part2),
        Parts(Day21.Part1, Day21.Part2),
        Parts(Day22.Part1, Day22.Part2),
        Parts(Day23.Part1, Day23.Part2),
        Parts(Day24.Part1, Day24.Part2),
        [input => Day25.Part1(input)],
    ];

    private static Solver[] Parts<T1, T2>(Func<string, T1> part1, Func<string, T2> part2) =>
        [input => part1(input), input => part2(input)];
}
