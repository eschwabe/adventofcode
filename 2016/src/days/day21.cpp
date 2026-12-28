// Day 21: Scrambled Letters and Hash
//
// Unscrambling undoes the operations from last to first. All of them are easy to reverse except the
// rotation based on a letter's position, where every rotation is tried to see which one fits.
#include <algorithm>
#include <ranges>
#include <stdexcept>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day21 {
namespace {

void rotate_left(std::string& text, std::size_t steps) {
    std::ranges::rotate(text, text.begin() + static_cast<std::ptrdiff_t>(steps % text.size()));
}

void rotate_right(std::string& text, std::size_t steps) {
    rotate_left(text, text.size() - (steps % text.size()));
}

void rotate_by_letter(std::string& text, char letter) {
    const std::size_t index = text.find(letter);
    rotate_right(text, 1 + index + (index >= 4 ? 1 : 0));
}

/// The original isn't always unique, but it is for the eight letters of the real password.
void undo_rotate_by_letter(std::string& text, char letter) {
    for (std::size_t steps = 0; steps < text.size(); ++steps) {
        std::string original = text;
        rotate_left(original, steps);
        std::string rotated = original;
        rotate_by_letter(rotated, letter);
        if (rotated == text) {
            text = original;
            return;
        }
    }
    throw std::invalid_argument("no rotation leads to " + text);
}

void swap_letters(std::string& text, char first, char second) {
    std::swap(text.at(text.find(first)), text.at(text.find(second)));
}

void reverse_span(std::string& text, std::size_t first, std::size_t last) {
    std::ranges::reverse(text.begin() + static_cast<std::ptrdiff_t>(first),
                         text.begin() + static_cast<std::ptrdiff_t>(last) + 1);
}

void move_letter(std::string& text, std::size_t from, std::size_t to) {
    const char letter = text.at(from);
    text.erase(from, 1);
    text.insert(to, 1, letter);
}

/// Carries out one operation, or reverses it if `undo` is set.
void apply(std::string& text, std::string_view line, bool undo) {
    const std::vector<std::string_view> parts = words(line);
    const std::vector<std::size_t> positions = numbers<std::size_t>(line);
    if (line.starts_with("swap position ") && positions.size() == 2) {
        std::swap(text.at(positions[0]), text.at(positions[1]));
    } else if (line.starts_with("swap letter ") && parts.size() == 6) {
        swap_letters(text, parts[2].front(), parts[5].front());
    } else if (line.starts_with("rotate based ") && parts.size() == 7) {
        (undo ? undo_rotate_by_letter : rotate_by_letter)(text, parts[6].front());
    } else if (line.starts_with("rotate left ") && positions.size() == 1) {
        (undo ? rotate_right : rotate_left)(text, positions[0]);
    } else if (line.starts_with("rotate right ") && positions.size() == 1) {
        (undo ? rotate_left : rotate_right)(text, positions[0]);
    } else if (line.starts_with("reverse ") && positions.size() == 2) {
        reverse_span(text, positions[0], positions[1]);
    } else if (line.starts_with("move ") && positions.size() == 2) {
        const auto [from, to] = std::pair(positions[0], positions[1]);
        move_letter(text, undo ? to : from, undo ? from : to);
    } else {
        throw std::invalid_argument("not an operation: " + std::string(line));
    }
}

}  // namespace

std::string scramble(std::string_view input, std::string password) {
    for (const std::string_view line : lines(input)) {
        apply(password, line, false);
    }
    return password;
}

std::string unscramble(std::string_view input, std::string scrambled) {
    const std::vector<std::string_view> operations = lines(input);
    for (const std::string_view line : operations | std::views::reverse) {
        apply(scrambled, line, true);
    }
    return scrambled;
}

Answer part1(std::string_view input) {
    return scramble(input, "abcdefgh");
}

Answer part2(std::string_view input) {
    return unscramble(input, "fbgdceah");
}

}  // namespace advent::day21
