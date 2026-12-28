// Day 8: Two-Factor Authentication
//
// Carry out the instructions on a screen of characters, then read the letters it shows.
#include <algorithm>
#include <stdexcept>
#include <vector>

#include "advent.h"
#include "days/days.h"
#include "letters.h"

namespace advent::day08 {
namespace {

constexpr std::size_t kWidth = 50;
constexpr std::size_t kHeight = 6;

using Screen = std::vector<std::string>;

/// Moves every pixel `steps` places towards the end, wrapping around.
void rotate(std::string& pixels, std::size_t steps) {
    const auto shift = static_cast<std::ptrdiff_t>(steps % pixels.size());
    std::ranges::rotate(pixels, pixels.end() - shift);
}

void apply(Screen& screen, std::string_view line) {
    const std::vector<std::size_t> values = numbers<std::size_t>(line);
    if (values.size() != 2) {
        throw std::invalid_argument("not an instruction: " + std::string(line));
    }
    const auto [first, second] = std::pair(values[0], values[1]);
    if (line.starts_with("rect ")) {
        for (std::size_t y = 0; y < second; ++y) {
            std::fill_n(screen.at(y).begin(), std::min(first, kWidth), '#');
        }
    } else if (line.starts_with("rotate row ")) {
        rotate(screen.at(first), second);
    } else if (line.starts_with("rotate column ")) {
        std::string column;
        for (const std::string& row : screen) {
            column += row.at(first);
        }
        rotate(column, second);
        for (std::size_t y = 0; y < kHeight; ++y) {
            screen[y][first] = column[y];
        }
    } else {
        throw std::invalid_argument("not an instruction: " + std::string(line));
    }
}

Screen draw(std::string_view input) {
    Screen screen(kHeight, std::string(kWidth, '.'));
    for (const std::string_view line : lines(input)) {
        apply(screen, line);
    }
    return screen;
}

}  // namespace

Answer part1(std::string_view input) {
    std::ptrdiff_t lit = 0;
    for (const std::string& row : draw(input)) {
        lit += std::ranges::count(row, '#');
    }
    return std::to_string(lit);
}

Answer part2(std::string_view input) {
    return read_letters(draw(input));
}

}  // namespace advent::day08
