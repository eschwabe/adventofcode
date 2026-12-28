// Advent of Code 2016: helpers shared by the runner, the days and the tests.
#pragma once

#include <charconv>
#include <cstddef>
#include <filesystem>
#include <stdexcept>
#include <string>
#include <string_view>
#include <system_error>
#include <vector>

namespace advent {

/// Path of a file in the local, gitignored `inputs/` directory.
std::filesystem::path input_path(std::string_view name);

/// Path of one of the puzzles' own examples in `examples/`.
std::filesystem::path example_path(std::string_view name);

/// The whole file, or an exception if it can't be read.
std::string read_file(const std::filesystem::path& path);

/// `text` without the whitespace around it.
std::string_view trim(std::string_view text);

/// Every line that isn't empty, without its line ending.
std::vector<std::string_view> lines(std::string_view text);

/// The pieces of `text` between spaces and other whitespace.
std::vector<std::string_view> words(std::string_view text);

/// `text` as a whole number, which may be negative. Throws if it is anything else.
template <typename Number = int>
Number to_number(std::string_view text) {
    Number value{};
    const char* const start = text.data();  // NOLINT(bugprone-suspicious-stringview-data-usage)
    const char* const end = start + text.size();
    const auto [stopped, error] = std::from_chars(start, end, value);
    if (error != std::errc{} || stopped != end) {
        throw std::invalid_argument("not a number: " + std::string(text));
    }
    return value;
}

/// Every run of digits in `text`. Signs are ignored, so "5-8" holds 5 and 8.
template <typename Number = int>
std::vector<Number> numbers(std::string_view text) {
    constexpr std::string_view kDigits = "0123456789";
    std::vector<Number> values;
    std::size_t start = text.find_first_of(kDigits);
    while (start != std::string_view::npos) {
        const std::size_t end = text.find_first_not_of(kDigits, start);
        values.push_back(to_number<Number>(text.substr(start, end - start)));
        start = text.find_first_of(kDigits, end);
    }
    return values;
}

}  // namespace advent
