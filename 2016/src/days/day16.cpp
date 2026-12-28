// Day 16: Dragon Checksum
//
// Both steps are simple enough to carry out as described, even for the 35 million characters of
// part 2, as long as the data is changed in place.
#include <algorithm>
#include <ranges>

#include "advent.h"
#include "days/days.h"

namespace advent::day16 {
namespace {

std::string fill(std::string_view state, std::size_t size) {
    std::string data(state);
    // The last round can go up to one character over twice the size.
    data.reserve((size * 2) + 1);
    while (data.size() < size) {
        const std::size_t old_size = data.size();
        data += '0';
        for (std::size_t i = old_size; i > 0; --i) {
            data += data[i - 1] == '0' ? '1' : '0';
        }
    }
    data.resize(size);
    return data;
}

}  // namespace

std::string checksum(std::string_view input, std::size_t disk_size) {
    const std::string_view state = trim(input);
    if (state.empty() || disk_size == 0) {
        return {};
    }
    std::string sum = fill(state, disk_size);
    while (sum.size() % 2 == 0) {
        for (std::size_t i = 0; i < sum.size() / 2; ++i) {
            sum[i] = sum[2 * i] == sum[(2 * i) + 1] ? '1' : '0';
        }
        sum.resize(sum.size() / 2);
    }
    return sum;
}

Answer part1(std::string_view input) {
    return checksum(input, 272);
}

Answer part2(std::string_view input) {
    return checksum(input, 35'651'584);
}

}  // namespace advent::day16
