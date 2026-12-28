// Reads the block capitals that day 8 draws.
#pragma once

#include <optional>
#include <string>
#include <vector>

namespace advent {

/// The capitals drawn by the '#' pixels of a screen six rows high, where each letter takes up five
/// columns. Nothing if any of them is unknown.
std::optional<std::string> read_letters(const std::vector<std::string>& screen);

}  // namespace advent
