// Day 22: Grid Computing
//
// For part 2 the grid works like a sliding puzzle. Data can only move into the one empty node, so a
// state is just where the empty node and the wanted data are, and a breadth-first search covers it.
#include <algorithm>
#include <map>
#include <optional>
#include <stdexcept>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day22 {
namespace {

struct Node {
    int size = 0;
    int used = 0;
    int available = 0;
};

using Grid = std::map<Point, Node>;

Grid parse(std::string_view input) {
    Grid grid;
    for (const std::string_view line : lines(input)) {
        if (!line.starts_with("/dev/grid/")) {
            continue;  // The headings.
        }
        // x, y, size, used, available and the percentage used.
        const std::vector<int> values = numbers(line);
        if (values.size() != 6) {
            throw std::invalid_argument("not a node: " + std::string(line));
        }
        grid[{.x = values[0], .y = values[1]}] = {
            .size = values[2], .used = values[3], .available = values[4]};
    }
    return grid;
}

}  // namespace

Answer part1(std::string_view input) {
    const Grid grid = parse(input);
    int pairs = 0;
    for (const auto& [a, from] : grid) {
        for (const auto& [b, to] : grid) {
            if (from.used != 0 && a != b && from.used <= to.available) {
                ++pairs;
            }
        }
    }
    return std::to_string(pairs);
}

/// Relies on the input having a single empty node, no other two nodes whose data fits together, and
/// data that either fits in all the ordinary nodes or, on the few very large nodes, in none of
/// them.
Answer part2(std::string_view input) {
    const Grid grid = parse(input);
    const auto empty = std::ranges::find_if(grid, [](const auto& n) { return n.second.used == 0; });
    if (empty == grid.end()) {
        return std::nullopt;
    }

    const int width = grid.rbegin()->first.x + 1;
    const int height = grid.rbegin()->first.y + 1;
    const std::size_t nodes = grid.size();
    if (nodes != static_cast<std::size_t>(width) * static_cast<std::size_t>(height)) {
        throw std::invalid_argument("the grid has gaps");
    }
    const auto id = [&](Point at) {
        return (static_cast<std::size_t>(at.y) * static_cast<std::size_t>(width)) +
               static_cast<std::size_t>(at.x);
    };
    std::vector<bool> movable(nodes);
    for (const auto& [at, node] : grid) {
        movable[id(at)] = node.used <= empty->second.size;
    }

    struct State {
        Point empty;
        Point wanted;
    };
    const Point target{};
    std::vector<bool> seen(nodes * nodes);
    std::vector<State> frontier = {{.empty = empty->first, .wanted = {.x = width - 1, .y = 0}}};
    for (int steps = 0; !frontier.empty(); ++steps) {
        std::vector<State> next_frontier;
        for (const State& state : frontier) {
            if (state.wanted == target) {
                return std::to_string(steps);
            }
            for (const Point direction : kDirections) {
                const Point from = state.empty + direction;
                if (from.x < 0 || from.x >= width || from.y < 0 || from.y >= height ||
                    !movable[id(from)]) {
                    continue;
                }
                // The data at `from` moves into the empty node, which leaves `from` empty.
                const State next{.empty = from,
                                 .wanted = from == state.wanted ? state.empty : state.wanted};
                const std::size_t key = (id(next.empty) * nodes) + id(next.wanted);
                if (!seen[key]) {
                    seen[key] = true;
                    next_frontier.push_back(next);
                }
            }
        }
        frontier = std::move(next_frontier);
    }
    return std::nullopt;
}

}  // namespace advent::day22
