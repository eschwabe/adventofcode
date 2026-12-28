// Day 15: Timing is Everything
//
// Line up the discs one at a time. Once some of them are lined up, waiting for the least common
// multiple of their sizes keeps them that way, so later discs are tried in bigger and bigger steps.
#include <cstdint>
#include <numeric>
#include <stdexcept>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day15 {
namespace {

struct Disc {
    std::int64_t positions = 0;
    std::int64_t start = 0;
};

std::vector<Disc> parse(std::string_view input) {
    std::vector<Disc> discs;
    for (const std::string_view line : lines(input)) {
        // The disc's number, its size, the time (always 0) and its position then.
        const std::vector<int> values = numbers(line);
        if (values.size() != 4 || values[1] == 0) {
            throw std::invalid_argument("not a disc: " + std::string(line));
        }
        discs.push_back({.positions = values[1], .start = values[3]});
    }
    return discs;
}

Answer first_time(const std::vector<Disc>& discs) {
    std::int64_t time = 0;
    std::int64_t step = 1;
    std::int64_t delay = 0;
    for (const Disc& disc : discs) {
        ++delay;
        std::int64_t tries = 0;
        while ((time + delay + disc.start) % disc.positions != 0) {
            time += step;
            // After a full turn of the disc, the same positions come around again.
            if (++tries == disc.positions) {
                return std::nullopt;
            }
        }
        step = std::lcm(step, disc.positions);
    }
    return std::to_string(time);
}

}  // namespace

Answer part1(std::string_view input) {
    return first_time(parse(input));
}

/// There is one more disc at the bottom.
Answer part2(std::string_view input) {
    std::vector<Disc> discs = parse(input);
    discs.push_back({.positions = 11, .start = 0});
    return first_time(discs);
}

}  // namespace advent::day15
