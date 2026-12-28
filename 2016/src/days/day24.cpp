// Day 24: Air Duct Spelunking
//
// Measure the distance between every two numbered locations with breadth-first searches, then try
// the locations in every order. There are few enough of them for that.
#include <algorithm>
#include <limits>
#include <map>
#include <numeric>
#include <stdexcept>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day24 {
namespace {

using Map = std::vector<std::string_view>;

char tile(const Map& map, Point at) {
    return map[static_cast<std::size_t>(at.y)][static_cast<std::size_t>(at.x)];
}

/// The numbered locations, in order.
std::map<char, Point> find_locations(const Map& map) {
    std::map<char, Point> locations;
    for (std::size_t y = 0; y < map.size(); ++y) {
        for (std::size_t x = 0; x < map[y].size(); ++x) {
            if (map[y][x] >= '0' && map[y][x] <= '9') {
                locations[map[y][x]] = {.x = static_cast<int>(x), .y = static_cast<int>(y)};
            }
        }
    }
    return locations;
}

/// Steps from `start` to every numbered location that can be reached. The map must have walls all
/// the way around.
std::map<char, int> distances_from(const Map& map, Point start) {
    std::map<char, int> distances;
    std::vector<std::vector<bool>> seen(map.size(), std::vector<bool>(map.front().size()));
    const auto visit = [&](Point at) {
        auto place = seen[static_cast<std::size_t>(at.y)][static_cast<std::size_t>(at.x)];
        const bool first_time = !place;
        place = true;
        return first_time;
    };
    visit(start);
    std::vector<Point> frontier = {start};
    for (int steps = 0; !frontier.empty(); ++steps) {
        std::vector<Point> next_frontier;
        for (const Point at : frontier) {
            if (tile(map, at) != '.') {
                distances[tile(map, at)] = steps;
            }
            for (const Point direction : kDirections) {
                const Point next = at + direction;
                if (tile(map, next) != '#' && visit(next)) {
                    next_frontier.push_back(next);
                }
            }
        }
        frontier = std::move(next_frontier);
    }
    return distances;
}

Answer shortest_route(std::string_view input, bool and_back) {
    const Map map = lines(input);
    const std::map<char, Point> locations = find_locations(map);
    if (!locations.contains('0')) {
        throw std::invalid_argument("there is no starting location");
    }

    std::map<char, std::map<char, int>> distances;
    std::vector<char> order;
    for (const auto& [name, at] : locations) {
        distances[name] = distances_from(map, at);
        if (distances[name].size() != locations.size()) {
            return std::nullopt;
        }
        if (name != '0') {
            order.push_back(name);
        }
    }

    int shortest = std::numeric_limits<int>::max();
    do {
        int length = 0;
        char last = '0';
        for (const char next : order) {
            length += distances[last][next];
            last = next;
        }
        if (and_back) {
            length += distances[last]['0'];
        }
        shortest = std::min(shortest, length);
    } while (std::ranges::next_permutation(order).found);
    return std::to_string(shortest);
}

}  // namespace

Answer part1(std::string_view input) {
    return shortest_route(input, false);
}

Answer part2(std::string_view input) {
    return shortest_route(input, true);
}

}  // namespace advent::day24
