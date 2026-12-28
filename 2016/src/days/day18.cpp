// Day 18: Like a Rogue
//
// The four rules for a trap come down to one: exactly one of the tiles to the left and right in the
// row above is a trap. The center tile makes no difference.
#include <algorithm>
#include <cstdint>

#include "advent.h"
#include "days/days.h"

namespace advent::day18 {

std::int64_t safe_tiles(std::string_view input, int rows) {
    // A safe tile on either side stands in for the walls.
    std::string row = '.' + std::string(trim(input)) + '.';
    std::string next = row;
    std::int64_t safe = 0;
    for (int i = 0; i < rows; ++i) {
        safe += std::ranges::count(row, '.') - 2;
        for (std::size_t x = 1; x + 1 < row.size(); ++x) {
            next[x] = row[x - 1] == row[x + 1] ? '.' : '^';
        }
        std::swap(row, next);
    }
    return safe;
}

Answer part1(std::string_view input) {
    return std::to_string(safe_tiles(input, 40));
}

Answer part2(std::string_view input) {
    return std::to_string(safe_tiles(input, 400'000));
}

}  // namespace advent::day18
