// Day 19: An Elephant Named Joseph
//
// Both versions of the game have a known pattern in who wins as the number of elves grows.
#include <cstdint>
#include <stdexcept>

#include "advent.h"
#include "days/days.h"

namespace advent::day19 {
namespace {

std::int64_t parse(std::string_view input) {
    const auto elves = to_number<std::int64_t>(trim(input));
    if (elves < 1) {
        throw std::invalid_argument("there must be at least one elf");
    }
    return elves;
}

/// The largest power of `base` that is less than or equal to `limit`.
std::int64_t largest_power(std::int64_t base, std::int64_t limit) {
    std::int64_t power = 1;
    while (power <= limit / base) {
        power *= base;
    }
    return power;
}

}  // namespace

/// This is the Josephus problem. With a power of two elves the first one wins, and each extra elf
/// moves the winner two places along.
Answer part1(std::string_view input) {
    const std::int64_t elves = parse(input);
    return std::to_string((2 * (elves - largest_power(2, elves))) + 1);
}

/// Stealing from across the circle, the last elf wins with a power of three elves. After that the
/// winner starts again from 1 and moves one place for each extra elf up to twice the power, then
/// two places each up to the next power.
Answer part2(std::string_view input) {
    const std::int64_t elves = parse(input);
    const std::int64_t power = largest_power(3, elves);
    if (elves == power) {
        return std::to_string(elves);
    }
    const std::int64_t extra = elves - power;
    return std::to_string(extra <= power ? extra : (2 * extra) - power);
}

}  // namespace advent::day19
