// Day 6: Signals and Noise
//
// Count the letters in each column, then take the most common for part 1 and the least common for
// part 2.
#include <algorithm>
#include <map>
#include <stdexcept>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day06 {
namespace {

using Counts = std::map<char, int>;

/// How often each letter appears in each column.
std::vector<Counts> count_columns(std::string_view input) {
    std::vector<Counts> columns;
    for (const std::string_view line : lines(input)) {
        if (columns.empty()) {
            columns.resize(line.size());
        }
        if (line.size() != columns.size()) {
            throw std::invalid_argument("messages differ in length");
        }
        for (std::size_t i = 0; i < line.size(); ++i) {
            ++columns[i][line[i]];
        }
    }
    return columns;
}

}  // namespace

Answer part1(std::string_view input) {
    std::string message;
    for (const Counts& counts : count_columns(input)) {
        message += std::ranges::max_element(counts, {}, &Counts::value_type::second)->first;
    }
    return message;
}

Answer part2(std::string_view input) {
    std::string message;
    for (const Counts& counts : count_columns(input)) {
        message += std::ranges::min_element(counts, {}, &Counts::value_type::second)->first;
    }
    return message;
}

}  // namespace advent::day06
