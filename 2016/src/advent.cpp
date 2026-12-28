#include "advent.h"

#include <fstream>
#include <sstream>
#include <stdexcept>

namespace advent {
namespace {

constexpr std::string_view kWhitespace = " \t\r\n";

/// The pieces of `text` between characters from `separators`.
std::vector<std::string_view> split(std::string_view text, std::string_view separators) {
    std::vector<std::string_view> pieces;
    std::size_t start = text.find_first_not_of(separators);
    while (start != std::string_view::npos) {
        const std::size_t end = text.find_first_of(separators, start);
        pieces.push_back(text.substr(start, end - start));
        start = text.find_first_not_of(separators, end);
    }
    return pieces;
}

}  // namespace

std::filesystem::path input_path(std::string_view name) {
    return std::filesystem::path(ADVENT_ROOT) / "inputs" / name;
}

std::filesystem::path example_path(std::string_view name) {
    return std::filesystem::path(ADVENT_ROOT) / "examples" / name;
}

std::string read_file(const std::filesystem::path& path) {
    const std::ifstream file(path, std::ios::binary);
    if (!file) {
        throw std::runtime_error("cannot read " + path.string());
    }
    std::ostringstream text;
    text << file.rdbuf();
    return text.str();
}

std::string_view trim(std::string_view text) {
    const std::size_t start = text.find_first_not_of(kWhitespace);
    if (start == std::string_view::npos) {
        return {};
    }
    return text.substr(start, text.find_last_not_of(kWhitespace) - start + 1);
}

std::vector<std::string_view> lines(std::string_view text) {
    return split(text, "\r\n");
}

std::vector<std::string_view> words(std::string_view text) {
    return split(text, kWhitespace);
}

}  // namespace advent
