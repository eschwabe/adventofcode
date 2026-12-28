// Day 2: Bathroom Security
//
// The keypad is a grid with blanks around the buttons, and a move onto a blank is ignored.
#include <stdexcept>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day02 {
namespace {

/// Rows of a keypad, with a border of spaces so that every move stays on the grid.
using Keypad = std::vector<std::string_view>;

char button(const Keypad& keypad, Point at) {
    return keypad[static_cast<std::size_t>(at.y)][static_cast<std::size_t>(at.x)];
}

Point find(const Keypad& keypad, char wanted) {
    for (std::size_t y = 0; y < keypad.size(); ++y) {
        const std::size_t x = keypad[y].find(wanted);
        if (x != std::string_view::npos) {
            return {.x = static_cast<int>(x), .y = static_cast<int>(y)};
        }
    }
    throw std::invalid_argument("no such button");
}

Point direction(char move) {
    switch (move) {
        case 'U':
            return kUp;
        case 'D':
            return kDown;
        case 'L':
            return kLeft;
        case 'R':
            return kRight;
        default:
            throw std::invalid_argument(std::string("not a move: ") + move);
    }
}

std::string code(std::string_view input, const Keypad& keypad) {
    Point finger = find(keypad, '5');
    std::string pressed;
    for (const std::string_view line : lines(input)) {
        for (const char move : line) {
            const Point next = finger + direction(move);
            if (button(keypad, next) != ' ') {
                finger = next;
            }
        }
        pressed += button(keypad, finger);
    }
    return pressed;
}

}  // namespace

Answer part1(std::string_view input) {
    return code(input, {
                           "     ",
                           " 123 ",
                           " 456 ",
                           " 789 ",
                           "     ",
                       });
}

Answer part2(std::string_view input) {
    return code(input, {
                           "       ",
                           "   1   ",
                           "  234  ",
                           " 56789 ",
                           "  ABC  ",
                           "   D   ",
                           "       ",
                       });
}

}  // namespace advent::day02
