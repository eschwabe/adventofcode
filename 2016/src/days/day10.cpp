// Day 10: Balance Bots
//
// Every bot acts once, as soon as it holds two chips, so the order doesn't change who compares what
// and a simple list of bots that are ready is enough.
#include <algorithm>
#include <map>
#include <stdexcept>
#include <utility>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day10 {
namespace {

struct Target {
    bool is_output = false;
    int number = 0;
};

struct Rule {
    Target low;
    Target high;
};

class Factory {
  public:
    explicit Factory(std::string_view input) {
        std::vector<std::pair<int, int>> chips;
        for (const std::string_view line : lines(input)) {
            const std::vector<std::string_view> parts = words(line);
            if (parts.size() == 6 && parts[0] == "value") {
                chips.emplace_back(to_number(parts[5]), to_number(parts[1]));
            } else if (parts.size() == 12 && parts[0] == "bot") {
                rules_[to_number(parts[1])] = {.low = parse_target(parts[5], parts[6]),
                                               .high = parse_target(parts[10], parts[11])};
            } else {
                throw std::invalid_argument("not an instruction: " + std::string(line));
            }
        }
        for (const auto& [bot, chip] : chips) {
            give({.is_output = false, .number = bot}, chip);
        }
        while (!ready_.empty()) {
            const int bot = ready_.back();
            ready_.pop_back();
            const auto [low, high] = std::ranges::minmax(held_[bot]);
            compared_by_[{low, high}] = bot;
            const Rule& rule = rules_.at(bot);
            give(rule.low, low);
            give(rule.high, high);
        }
    }

    /// Who compared each pair of chips, with the lower one first.
    [[nodiscard]] const std::map<std::pair<int, int>, int>& compared_by() const {
        return compared_by_;
    }

    /// The last chip put in each output bin.
    [[nodiscard]] const std::map<int, int>& outputs() const {
        return outputs_;
    }

  private:
    static Target parse_target(std::string_view kind, std::string_view number) {
        return {.is_output = kind == "output", .number = to_number(number)};
    }

    void give(Target target, int chip) {
        if (target.is_output) {
            outputs_[target.number] = chip;
            return;
        }
        std::vector<int>& chips = held_[target.number];
        chips.push_back(chip);
        if (chips.size() == 2) {
            ready_.push_back(target.number);
        }
    }

    std::map<int, Rule> rules_;
    std::map<int, std::vector<int>> held_;
    std::vector<int> ready_;
    std::map<std::pair<int, int>, int> compared_by_;
    std::map<int, int> outputs_;
};

}  // namespace

std::optional<int> comparing_bot(std::string_view input, int low, int high) {
    const Factory factory(input);
    const auto bot = factory.compared_by().find({low, high});
    if (bot == factory.compared_by().end()) {
        return std::nullopt;
    }
    return bot->second;
}

Answer part1(std::string_view input) {
    const std::optional<int> bot = comparing_bot(input, 17, 61);
    return bot ? Answer(std::to_string(*bot)) : std::nullopt;
}

Answer part2(std::string_view input) {
    const Factory factory(input);
    int product = 1;
    for (const int bin : {0, 1, 2}) {
        const auto chip = factory.outputs().find(bin);
        if (chip == factory.outputs().end()) {
            return std::nullopt;
        }
        product *= chip->second;
    }
    return std::to_string(product);
}

}  // namespace advent::day10
