// Day 13: A Maze of Twisty Little Cubicles
//
// Breadth-first search, working out whether a position is a wall only when the search gets there.
#include <bit>
#include <set>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day13 {
namespace {

constexpr Point kStart{.x = 1, .y = 1};

bool is_open(Point at, int favorite) {
    if (at.x < 0 || at.y < 0) {
        return false;
    }
    const int sum = (at.x * at.x) + (3 * at.x) + (2 * at.x * at.y) + at.y + (at.y * at.y);
    return std::popcount(static_cast<unsigned>(sum + favorite)) % 2 == 0;
}

/// Calls `visit(steps, positions)` with the positions first reached after each number of steps,
/// until it returns true or there is nowhere left to go.
template <typename Visit>
void explore(std::string_view input, Visit visit) {
    const int favorite = to_number(trim(input));
    std::set<Point> seen = {kStart};
    std::set<Point> frontier = {kStart};
    for (int steps = 0; !frontier.empty() && !visit(steps, frontier); ++steps) {
        std::set<Point> next_frontier;
        for (const Point at : frontier) {
            for (const Point direction : kDirections) {
                const Point next = at + direction;
                if (is_open(next, favorite) && seen.insert(next).second) {
                    next_frontier.insert(next);
                }
            }
        }
        frontier = std::move(next_frontier);
    }
}

}  // namespace

std::optional<int> fewest_steps(std::string_view input, Point target) {
    std::optional<int> fewest;
    explore(input, [&](int steps, const std::set<Point>& positions) {
        if (positions.contains(target)) {
            fewest = steps;
        }
        return fewest.has_value();
    });
    return fewest;
}

Answer part1(std::string_view input) {
    const std::optional<int> steps = fewest_steps(input, {.x = 31, .y = 39});
    return steps ? Answer(std::to_string(*steps)) : std::nullopt;
}

/// Positions within 50 steps, including the start.
Answer part2(std::string_view input) {
    std::size_t reached = 0;
    explore(input, [&](int steps, const std::set<Point>& positions) {
        reached += positions.size();
        return steps == 50;
    });
    return std::to_string(reached);
}

}  // namespace advent::day13
