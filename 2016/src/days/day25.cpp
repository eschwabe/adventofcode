// Day 25: Clock Signal
//
// Try each starting value in turn. The signal goes on forever if it is right up to a point where
// the computer is in a state it has been in before.
#include <cstdint>
#include <set>
#include <stdexcept>
#include <tuple>

#include "assembunny.h"
#include "days/days.h"

namespace advent::day25 {
namespace {

/// Whether the computer transmits 0, 1, 0, 1 and so on forever.
bool is_clock(Assembunny computer) {
    std::set<std::tuple<std::size_t, Registers, std::int64_t>> seen;
    std::int64_t expected = 0;
    while (seen.emplace(computer.position(), computer.registers, expected).second) {
        if (computer.run() != expected) {
            return false;
        }
        expected = 1 - expected;
    }
    return true;
}

}  // namespace

/// Relies on some starting value giving a clock signal, as the puzzle promises.
Answer part1(std::string_view input) {
    const Assembunny program(input);
    if (program.can_toggle()) {
        throw std::invalid_argument(
            "a program that changes itself has more state than is compared");
    }
    for (std::int64_t start = 1;; ++start) {
        Assembunny computer = program;
        computer.registers[0] = start;
        if (is_clock(std::move(computer))) {
            return std::to_string(start);
        }
    }
}

}  // namespace advent::day25
