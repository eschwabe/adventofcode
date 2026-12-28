// Day 1: No Time for a Taxicab
//
// Follow the turns one block at a time, because part 2 asks for the first block visited twice and
// that can be in the middle of a straight stretch.
#include <set>
#include <stdexcept>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day01 {
namespace {

constexpr Point kStart{};

/// Every block stepped on, in order, beginning with the start.
std::vector<Point> walk(std::string_view input) {
    std::vector<Point> path = {kStart};
    Point facing = kUp;
    for (std::string_view step : words(input)) {
        if (step.ends_with(',')) {
            step.remove_suffix(1);
        }
        if (step.starts_with('L')) {
            facing = {.x = facing.y, .y = -facing.x};
        } else if (step.starts_with('R')) {
            facing = {.x = -facing.y, .y = facing.x};
        } else {
            throw std::invalid_argument("not a turn: " + std::string(step));
        }
        for (int blocks = to_number(step.substr(1)); blocks > 0; --blocks) {
            path.push_back(path.back() + facing);
        }
    }
    return path;
}

}  // namespace

Answer part1(std::string_view input) {
    return std::to_string(distance(kStart, walk(input).back()));
}

Answer part2(std::string_view input) {
    std::set<Point> visited;
    for (const Point block : walk(input)) {
        if (!visited.insert(block).second) {
            return std::to_string(distance(kStart, block));
        }
    }
    return std::nullopt;
}

}  // namespace advent::day01
