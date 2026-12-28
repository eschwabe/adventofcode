// The MD5 hash that days 5, 14 and 17 are built on.
#pragma once

#include <array>
#include <cstdint>
#include <string>
#include <string_view>

namespace advent {

using Digest = std::array<std::uint8_t, 16>;

/// MD5 digest of `message` (RFC 1321).
Digest md5(std::string_view message);

/// The digest as 32 lowercase hexadecimal digits.
std::string to_hex(const Digest& digest);

}  // namespace advent
