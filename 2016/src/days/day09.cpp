// Day 9: Explosives in Cyberspace
//
// Only the length matters, so nothing is ever decompressed. For part 2 the length of each repeated
// section is worked out the same way, by recursion.
#include <cstdint>
#include <stdexcept>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day09 {
namespace {

/// Decompressed length of `text`. `nested` says whether markers inside repeated sections count.
/// Whitespace isn't expected within the text.
std::int64_t decompressed_length(std::string_view text, bool nested) {
    std::int64_t length = 0;
    while (true) {
        const std::size_t open = text.find('(');
        if (open == std::string_view::npos) {
            return length + static_cast<std::int64_t>(text.size());
        }
        const std::size_t close = text.find(')', open);
        const auto marker = numbers<std::size_t>(text.substr(open, close - open));
        if (close == std::string_view::npos || marker.size() != 2) {
            throw std::invalid_argument("incomplete marker");
        }
        const std::string_view section = text.substr(close + 1, marker[0]);
        const std::int64_t section_length = nested ? decompressed_length(section, nested)
                                                   : static_cast<std::int64_t>(section.size());
        length += static_cast<std::int64_t>(open);
        length += section_length * static_cast<std::int64_t>(marker[1]);
        text.remove_prefix(close + 1 + section.size());
    }
}

}  // namespace

Answer part1(std::string_view input) {
    return std::to_string(decompressed_length(trim(input), false));
}

Answer part2(std::string_view input) {
    return std::to_string(decompressed_length(trim(input), true));
}

}  // namespace advent::day09
