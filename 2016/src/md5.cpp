#include "md5.h"

#include <algorithm>
#include <bit>
#include <cstddef>

namespace advent {
namespace {

using Word = std::uint32_t;
using State = std::array<Word, 4>;

constexpr std::size_t kBlockSize = 64;

/// Left-rotation amounts, four per round, repeated through the round.
constexpr std::array<std::array<int, 4>, 4> kShifts = {{
    {7, 12, 17, 22},
    {5, 9, 14, 20},
    {4, 11, 16, 23},
    {6, 10, 15, 21},
}};

/// `floor(2^32 * |sin(i + 1)|)` for each step `i`, as specified by RFC 1321.
constexpr std::array<Word, 64> kSines = {
    0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
    0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
    0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
    0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed, 0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
    0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
    0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
    0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
    0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
};

/// One round of 16 steps. `index` picks the message word for each step (modulo 16) and `mix` is
/// the round's bitwise function.
template <std::size_t Round, typename Index, typename Mix>
void run_round(State& state, const std::array<Word, 16>& block_words, Index index, Mix mix) {
    auto [a, b, c, d] = state;
    for (std::size_t i = 0; i < 16; ++i) {
        const Word sum = a + mix(b, c, d) + kSines[(Round * 16) + i] + block_words[index(i) % 16];
        a = d;
        d = c;
        c = b;
        b += std::rotl(sum, kShifts[Round][i % 4]);
    }
    state = {a, b, c, d};
}

/// Mixes one 64-byte block into the state.
void compress(State& state, std::string_view block) {
    std::array<Word, 16> block_words{};
    for (std::size_t i = 0; i < kBlockSize; ++i) {
        const Word byte = static_cast<std::uint8_t>(block[i]);
        block_words[i / 4] |= byte << (i % 4 * 8);
    }

    State mixed = state;
    run_round<0>(
        mixed, block_words, [](std::size_t i) { return i; },
        [](Word b, Word c, Word d) { return (b & c) | (~b & d); });
    run_round<1>(
        mixed, block_words, [](std::size_t i) { return (5 * i) + 1; },
        [](Word b, Word c, Word d) { return (d & b) | (~d & c); });
    run_round<2>(
        mixed, block_words, [](std::size_t i) { return (3 * i) + 5; },
        [](Word b, Word c, Word d) { return b ^ c ^ d; });
    run_round<3>(
        mixed, block_words, [](std::size_t i) { return 7 * i; },
        [](Word b, Word c, Word d) { return c ^ (b | ~d); });

    for (std::size_t i = 0; i < state.size(); ++i) {
        state[i] += mixed[i];
    }
}

}  // namespace

Digest md5(std::string_view message) {
    State state = {0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476};
    std::string_view rest = message;
    for (; rest.size() >= kBlockSize; rest.remove_prefix(kBlockSize)) {
        compress(state, rest.substr(0, kBlockSize));
    }

    // Padding: a 1 bit, zeroes, then the message length in bits. It spills into a second block when
    // the length doesn't fit after the remaining bytes.
    std::array<char, 2 * kBlockSize> tail{};
    std::ranges::copy(rest, tail.begin());
    tail[rest.size()] = static_cast<char>(0x80);
    const std::size_t end = rest.size() < kBlockSize - 8 ? kBlockSize : 2 * kBlockSize;
    const std::uint64_t bits = std::uint64_t{message.size()} * 8;
    for (std::size_t i = 0; i < 8; ++i) {
        tail[end - 8 + i] = static_cast<char>(bits >> (8 * i));
    }
    for (std::size_t start = 0; start < end; start += kBlockSize) {
        compress(state, std::string_view(tail.data() + start, kBlockSize));
    }

    Digest digest{};
    for (std::size_t i = 0; i < digest.size(); ++i) {
        digest[i] = static_cast<std::uint8_t>(state[i / 4] >> (i % 4 * 8));
    }
    return digest;
}

std::string to_hex(const Digest& digest) {
    constexpr std::string_view kHexDigits = "0123456789abcdef";
    std::string hex;
    hex.reserve(digest.size() * 2);
    for (const std::uint8_t byte : digest) {
        hex += kHexDigits[byte / 16];
        hex += kHexDigits[byte % 16];
    }
    return hex;
}

}  // namespace advent
