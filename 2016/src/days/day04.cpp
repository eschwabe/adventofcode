// Day 4: Security Through Obscurity
//
// A room is real if its checksum is its five most common letters. Decrypting a name is a Caesar
// shift by the sector ID.
#include <algorithm>
#include <array>
#include <numeric>
#include <stdexcept>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day04 {
namespace {

constexpr int kLetters = 26;
constexpr std::size_t kChecksumSize = 5;

struct Room {
    std::string_view name;
    int sector = 0;
    std::string_view checksum;
};

/// Reads a room such as `a-b-c-987[abcde]`.
Room parse_room(std::string_view line) {
    const std::size_t dash = line.rfind('-');
    const std::size_t bracket = line.find('[');
    if (dash == std::string_view::npos || bracket == std::string_view::npos || bracket < dash ||
        !line.ends_with(']')) {
        throw std::invalid_argument("not a room: " + std::string(line));
    }
    return {.name = line.substr(0, dash),
            .sector = to_number(line.substr(dash + 1, bracket - dash - 1)),
            .checksum = line.substr(bracket + 1, line.size() - bracket - 2)};
}

std::string expected_checksum(std::string_view name) {
    std::string alphabet(kLetters, 'a');
    std::iota(alphabet.begin(), alphabet.end(), 'a');
    // A stable sort leaves ties in alphabetical order.
    std::ranges::stable_sort(alphabet, std::ranges::greater{},
                             [&](char letter) { return std::ranges::count(name, letter); });
    return alphabet.substr(0, kChecksumSize);
}

std::vector<Room> real_rooms(std::string_view input) {
    std::vector<Room> rooms;
    for (const std::string_view line : lines(input)) {
        const Room room = parse_room(line);
        if (room.checksum == expected_checksum(room.name)) {
            rooms.push_back(room);
        }
    }
    return rooms;
}

}  // namespace

std::string decrypt(std::string_view name, int sector) {
    std::string decrypted(name);
    for (char& letter : decrypted) {
        letter =
            letter == '-' ? ' ' : static_cast<char>('a' + ((letter - 'a' + sector) % kLetters));
    }
    return decrypted;
}

Answer part1(std::string_view input) {
    int sum = 0;
    for (const Room& room : real_rooms(input)) {
        sum += room.sector;
    }
    return std::to_string(sum);
}

Answer part2(std::string_view input) {
    for (const Room& room : real_rooms(input)) {
        if (decrypt(room.name, room.sector).find("northpole") != std::string::npos) {
            return std::to_string(room.sector);
        }
    }
    return std::nullopt;
}

}  // namespace advent::day04
