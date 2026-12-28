// Day 14: One-Time Pad
//
// Only the runs of repeated digits in each hash matter, so those are all that is kept. Part 2 needs
// about 50 million hashes, which are shared between threads.
#include <cstdint>
#include <optional>
#include <vector>

#include "advent.h"
#include "days/days.h"
#include "md5.h"
#include "parallel.h"

namespace advent::day14 {
namespace {

constexpr int kKeys = 64;
constexpr std::size_t kLookahead = 1000;

/// Hashes to work out at a time.
constexpr std::size_t kBatch = 2048;

/// The repeated digits in a hash.
struct Runs {
    std::optional<char> triple;  // The first digit that appears three times in a row.
    std::string quintuples;      // Every digit that appears five times in a row.
};

Runs find_runs(std::string_view hash) {
    Runs runs;
    std::size_t length = 0;
    for (std::size_t i = 0; i < hash.size(); ++i) {
        length = i > 0 && hash[i] == hash[i - 1] ? length + 1 : 1;
        if (length == 3 && !runs.triple) {
            runs.triple = hash[i];
        } else if (length == 5) {
            runs.quintuples += hash[i];
        }
    }
    return runs;
}

Runs hash_runs(std::string_view salt, std::size_t index, int extra_hashes) {
    std::string hash = to_hex(md5(std::string(salt) + std::to_string(index)));
    for (int i = 0; i < extra_hashes; ++i) {
        hash = to_hex(md5(hash));
    }
    return find_runs(hash);
}

Answer last_key_index(std::string_view input, int extra_hashes) {
    const std::string_view salt = trim(input);
    std::vector<Runs> stream;
    int keys = 0;
    for (std::size_t index = 0;; ++index) {
        while (stream.size() <= index + kLookahead) {
            const std::size_t first = stream.size();
            for (Runs& runs : parallel_map(kBatch, [&](std::size_t i) {
                     return hash_runs(salt, first + i, extra_hashes);
                 })) {
                stream.push_back(std::move(runs));
            }
        }
        const std::optional<char> digit = stream[index].triple;
        if (!digit) {
            continue;
        }
        for (std::size_t later = index + 1; later <= index + kLookahead; ++later) {
            if (stream[later].quintuples.find(*digit) != std::string::npos) {
                ++keys;
                break;
            }
        }
        if (keys == kKeys) {
            return std::to_string(index);
        }
    }
}

}  // namespace

Answer part1(std::string_view input) {
    return last_key_index(input, 0);
}

Answer part2(std::string_view input) {
    return last_key_index(input, 2016);
}

}  // namespace advent::day14
