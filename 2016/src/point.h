// Grid positions and directions.
#pragma once

#include <array>
#include <compare>
#include <cstdlib>

namespace advent {

/// A position or a step on a grid. `y` grows downwards.
struct Point {
    int x = 0;
    int y = 0;

    friend auto operator<=>(const Point&, const Point&) = default;

    friend Point operator+(Point a, Point b) {
        return {.x = a.x + b.x, .y = a.y + b.y};
    }
};

inline constexpr Point kUp{.x = 0, .y = -1};
inline constexpr Point kDown{.x = 0, .y = 1};
inline constexpr Point kLeft{.x = -1, .y = 0};
inline constexpr Point kRight{.x = 1, .y = 0};
inline constexpr std::array kDirections = {kUp, kDown, kLeft, kRight};

/// Steps between two positions when only moving along the grid.
inline int distance(Point a, Point b) {
    return std::abs(a.x - b.x) + std::abs(a.y - b.y);
}

}  // namespace advent
