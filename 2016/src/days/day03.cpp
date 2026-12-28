// Day 3: Squares With Three Sides
//
// Three lengths make a triangle when the two shortest add up to more than the longest.
#include <algorithm>
#include <array>
#include <stdexcept>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day03 {
namespace {

using Sides = std::array<int, 3>;

std::vector<Sides> parse(std::string_view input) {
    std::vector<Sides> rows;
    for (const std::string_view line : lines(input)) {
        const std::vector<int> row = numbers(line);
        if (row.size() != 3) {
            throw std::invalid_argument("expected three lengths: " + std::string(line));
        }
        rows.push_back({row[0], row[1], row[2]});
    }
    return rows;
}

bool is_triangle(Sides sides) {
    std::ranges::sort(sides);
    return sides[0] + sides[1] > sides[2];
}

}  // namespace

Answer part1(std::string_view input) {
    return std::to_string(std::ranges::count_if(parse(input), is_triangle));
}

/// Triangles are listed down the columns here, so each block of three rows holds three of them.
Answer part2(std::string_view input) {
    const std::vector<Sides> rows = parse(input);
    int triangles = 0;
    for (std::size_t top = 0; top + 2 < rows.size(); top += 3) {
        for (std::size_t column = 0; column < 3; ++column) {
            const Sides sides = {rows[top][column], rows[top + 1][column], rows[top + 2][column]};
            triangles += is_triangle(sides) ? 1 : 0;
        }
    }
    return std::to_string(triangles);
}

}  // namespace advent::day03
