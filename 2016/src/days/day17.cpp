// Day 17: Two Steps Forward
//
// The doors depend on the whole path, so positions can't be marked as visited. Every path is
// followed until it reaches the vault or runs into locked doors. Going one step at a time, the
// first path to arrive is the shortest and the last one is the longest.
#include <string>
#include <vector>

#include "advent.h"
#include "days/days.h"
#include "md5.h"

namespace advent::day17 {
namespace {

constexpr int kSize = 4;
constexpr Point kVault{.x = kSize - 1, .y = kSize - 1};

/// In the same order as `kDirections`, which is also the order of the hash's digits.
constexpr std::string_view kMoves = "UDLR";

struct Walk {
    Point at;
    std::string path;
};

struct Routes {
    std::optional<std::string> shortest;
    std::size_t longest = 0;
};

Routes explore(std::string_view input) {
    const std::string passcode(trim(input));
    Routes routes;
    std::vector<Walk> frontier = {{}};
    while (!frontier.empty()) {
        std::vector<Walk> next_frontier;
        for (const Walk& walk : frontier) {
            if (walk.at == kVault) {
                if (!routes.shortest) {
                    routes.shortest = walk.path;
                }
                routes.longest = walk.path.size();
                continue;
            }
            const std::string doors = to_hex(md5(passcode + walk.path));
            for (std::size_t i = 0; i < kMoves.size(); ++i) {
                const Point next = walk.at + kDirections[i];
                const bool inside = next.x >= 0 && next.x < kSize && next.y >= 0 && next.y < kSize;
                if (inside && doors[i] >= 'b' && doors[i] <= 'f') {
                    next_frontier.push_back({.at = next, .path = walk.path + kMoves[i]});
                }
            }
        }
        frontier = std::move(next_frontier);
    }
    return routes;
}

}  // namespace

Answer part1(std::string_view input) {
    return explore(input).shortest;
}

Answer part2(std::string_view input) {
    const Routes routes = explore(input);
    return routes.shortest ? Answer(std::to_string(routes.longest)) : std::nullopt;
}

}  // namespace advent::day17
