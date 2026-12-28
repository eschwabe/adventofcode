// Day 5: How About a Nice Game of Chess?
//
// Brute-force search for hashes that start with five zeroes. The indexes are split into blocks and
// shared between threads, and the hits are then used in index order.
#include <cstdint>
#include <vector>

#include "advent.h"
#include "days/days.h"
#include "md5.h"
#include "parallel.h"

namespace advent::day05 {
namespace {

constexpr std::size_t kPasswordSize = 8;
constexpr std::string_view kHexDigits = "0123456789abcdef";

/// Indexes per block, and blocks to search before looking at the hits.
constexpr std::size_t kBlockSize = 1U << 14U;
constexpr std::size_t kBlocks = 64;

/// The sixth and seventh digits of a hash that starts with five zeroes.
struct Hit {
    std::uint8_t sixth = 0;
    std::uint8_t seventh = 0;
};

std::vector<Hit> search_block(std::string_view door, std::size_t block) {
    std::vector<Hit> hits;
    std::string message;
    for (std::size_t index = block * kBlockSize; index < (block + 1) * kBlockSize; ++index) {
        message.assign(door);
        message += std::to_string(index);
        const Digest digest = md5(message);
        if (digest[0] == 0 && digest[1] == 0 && digest[2] < 0x10) {
            hits.push_back(
                {.sixth = digest[2], .seventh = static_cast<std::uint8_t>(digest[3] / 16)});
        }
    }
    return hits;
}

/// Passes every hit to `use`, in index order, until it returns true.
template <typename Use>
void for_each_hit(std::string_view input, Use use) {
    const std::string_view door = trim(input);
    for (std::size_t first = 0;; first += kBlocks) {
        const auto blocks =
            parallel_map(kBlocks, [&](std::size_t i) { return search_block(door, first + i); });
        for (const std::vector<Hit>& hits : blocks) {
            for (const Hit hit : hits) {
                if (use(hit)) {
                    return;
                }
            }
        }
    }
}

}  // namespace

Answer part1(std::string_view input) {
    std::string password;
    for_each_hit(input, [&](Hit hit) {
        password += kHexDigits[hit.sixth];
        return password.size() == kPasswordSize;
    });
    return password;
}

/// The sixth digit is a position here, and only the first hit for each position counts.
Answer part2(std::string_view input) {
    std::string password(kPasswordSize, ' ');
    std::size_t missing = kPasswordSize;
    for_each_hit(input, [&](Hit hit) {
        if (hit.sixth < kPasswordSize && password[hit.sixth] == ' ') {
            password[hit.sixth] = kHexDigits[hit.seventh];
            --missing;
        }
        return missing == 0;
    });
    return password;
}

}  // namespace advent::day05
