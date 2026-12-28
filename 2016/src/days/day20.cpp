// Day 20: Firewall Rules
//
// Go through the blocked ranges in order of their start. Any gap between the end of what is blocked
// so far and the next start is allowed.
#include <algorithm>
#include <stdexcept>
#include <utility>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day20 {
namespace {

constexpr std::int64_t kHighest = 4'294'967'295;

using Range = std::pair<std::int64_t, std::int64_t>;

std::vector<Range> parse(std::string_view input) {
    std::vector<Range> ranges;
    for (const std::string_view line : lines(input)) {
        const auto ends = numbers<std::int64_t>(line);
        if (ends.size() != 2) {
            throw std::invalid_argument("not a range: " + std::string(line));
        }
        ranges.emplace_back(ends[0], ends[1]);
    }
    return ranges;
}

}  // namespace

Allowed allowed(std::string_view input, std::int64_t highest) {
    std::vector<Range> ranges = parse(input);
    ranges.emplace_back(highest + 1, highest + 1);
    std::ranges::sort(ranges);

    Allowed result;
    std::int64_t next = 0;  // The lowest address not dealt with yet.
    for (const auto& [first, last] : ranges) {
        if (first > next) {
            if (!result.lowest) {
                result.lowest = next;
            }
            result.count += first - next;
        }
        next = std::max(next, last + 1);
    }
    return result;
}

Answer part1(std::string_view input) {
    const std::optional<std::int64_t> lowest = allowed(input, kHighest).lowest;
    return lowest ? Answer(std::to_string(*lowest)) : std::nullopt;
}

Answer part2(std::string_view input) {
    return std::to_string(allowed(input, kHighest).count);
}

}  // namespace advent::day20
