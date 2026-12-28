#include "letters.h"

#include <cstddef>
#include <map>
#include <string_view>

namespace advent {
namespace {

constexpr std::size_t kSpacing = 5;
constexpr std::size_t kWidth = 4;

/// The site's block capitals: six rows of four columns each, joined top to bottom.
const std::map<std::string_view, char>& glyphs() {
    static const std::map<std::string_view, char> kGlyphs = {
        {".##.#..##..######..##..#", 'A'},
        {"###.#..####.#..##..####.", 'B'},
        {".##.#..##...#...#..#.##.", 'C'},
        {"#####...###.#...#...####", 'E'},
        {"#####...###.#...#...#...", 'F'},
        {".##.#..##...#.###..#.###", 'G'},
        {"#..##..######..##..##..#", 'H'},
        {".###..#...#...#...#..###", 'I'},
        {"..##...#...#...##..#.##.", 'J'},
        {"#..##.#.##..#.#.#.#.#..#", 'K'},
        {"#...#...#...#...#...####", 'L'},
        {".##.#..##..##..##..#.##.", 'O'},
        {"###.#..##..####.#...#...", 'P'},
        {"###.#..##..####.#.#.#..#", 'R'},
        {".####...#....##....####.", 'S'},
        {"#..##..##..##..##..#.##.", 'U'},
        // Y is five columns wide, so its last column is missing here.
        {"#...#....#.#..#...#...#.", 'Y'},
        {"####...#..#..#..#...####", 'Z'},
    };
    return kGlyphs;
}

}  // namespace

std::optional<std::string> read_letters(const std::vector<std::string>& screen) {
    if (screen.empty()) {
        return std::nullopt;
    }
    std::string letters;
    for (std::size_t left = 0; left < screen.front().size(); left += kSpacing) {
        std::string pixels;
        for (const std::string& row : screen) {
            pixels += row.substr(left, kWidth);
        }
        const auto glyph = glyphs().find(pixels);
        if (glyph == glyphs().end()) {
            return std::nullopt;
        }
        letters += glyph->second;
    }
    return letters;
}

}  // namespace advent
