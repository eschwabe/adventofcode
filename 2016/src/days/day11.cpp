// Day 11: Radioisotope Thermoelectric Generators
//
// Breadth-first search over where everything is. The elements are interchangeable: swapping two of
// them changes nothing about the moves left. So a state is the sorted list of (generator floor,
// chip floor) pairs, which leaves far fewer states to visit.
#include <algorithm>
#include <array>
#include <cstdint>
#include <map>
#include <stdexcept>
#include <unordered_set>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day11 {
namespace {

constexpr int kTopFloor = 3;
constexpr std::size_t kMaxPairs = 15;

/// Where an element's generator and microchip are, with the lowest floor as 0.
struct Pair {
    int generator = 0;
    int chip = 0;

    friend auto operator<=>(const Pair&, const Pair&) = default;
};

struct State {
    int elevator = 0;
    std::vector<Pair> pairs;

    /// The state as a number: two bits for each floor. The order of the pairs makes no difference.
    [[nodiscard]] std::uint64_t key() const {
        std::vector<Pair> sorted = pairs;
        std::ranges::sort(sorted);
        auto key = static_cast<std::uint64_t>(elevator);
        for (const Pair& pair : sorted) {
            key = key << 4U | static_cast<std::uint64_t>((pair.generator * 4) + pair.chip);
        }
        return key;
    }

    /// Whether every chip on `floor` is with its own generator or away from all generators.
    [[nodiscard]] bool is_safe(int floor) const {
        const bool radiation =
            std::ranges::any_of(pairs, [&](const Pair& pair) { return pair.generator == floor; });
        const bool exposed = std::ranges::any_of(
            pairs, [&](const Pair& pair) { return pair.chip == floor && pair.generator != floor; });
        return !radiation || !exposed;
    }

    [[nodiscard]] bool is_done() const {
        return std::ranges::all_of(pairs, [](const Pair& pair) {
            return pair.generator == kTopFloor && pair.chip == kTopFloor;
        });
    }
};

/// The input names one floor per line, starting with the lowest.
State parse(std::string_view input) {
    std::map<std::string, Pair> pairs;
    int floor = 0;
    for (const std::string_view line : lines(input)) {
        const std::vector<std::string_view> parts = words(line);
        for (std::size_t i = 1; i < parts.size(); ++i) {
            // "a hydrogen generator" or "a hydrogen-compatible microchip"
            const std::string element(parts[i - 1].substr(0, parts[i - 1].find('-')));
            if (parts[i].starts_with("generator")) {
                pairs[element].generator = floor;
            } else if (parts[i].starts_with("microchip")) {
                pairs[element].chip = floor;
            }
        }
        ++floor;
    }

    State state;
    for (const auto& [element, pair] : pairs) {
        state.pairs.push_back(pair);
    }
    return state;
}

/// Every safe state that one trip of the elevator can lead to.
std::vector<State> trips(const State& state) {
    // Items are numbered with the generators at even places and the chips at odd ones.
    const auto floor_of = [](State& s, std::size_t item) -> int& {
        Pair& pair = s.pairs[item / 2];
        return item % 2 == 0 ? pair.generator : pair.chip;
    };
    State current = state;
    std::vector<std::size_t> here;
    for (std::size_t item = 0; item < state.pairs.size() * 2; ++item) {
        if (floor_of(current, item) == state.elevator) {
            here.push_back(item);
        }
    }

    std::vector<State> results;
    for (const int floor : {state.elevator - 1, state.elevator + 1}) {
        if (floor < 0 || floor > kTopFloor) {
            continue;
        }
        for (std::size_t i = 0; i < here.size(); ++i) {
            // Starting at j = i covers taking a single item.
            for (std::size_t j = i; j < here.size(); ++j) {
                State next = state;
                next.elevator = floor;
                floor_of(next, here[i]) = floor;
                floor_of(next, here[j]) = floor;
                if (next.is_safe(state.elevator) && next.is_safe(floor)) {
                    results.push_back(std::move(next));
                }
            }
        }
    }
    return results;
}

Answer fewest_steps(State start) {
    if (start.pairs.size() > kMaxPairs) {
        throw std::invalid_argument("too many elements");
    }
    std::unordered_set<std::uint64_t> seen = {start.key()};
    std::vector<State> frontier = {std::move(start)};
    for (int steps = 0; !frontier.empty(); ++steps) {
        std::vector<State> next_frontier;
        for (const State& state : frontier) {
            if (state.is_done()) {
                return std::to_string(steps);
            }
            for (State& next : trips(state)) {
                if (seen.insert(next.key()).second) {
                    next_frontier.push_back(std::move(next));
                }
            }
        }
        frontier = std::move(next_frontier);
    }
    return std::nullopt;
}

}  // namespace

Answer part1(std::string_view input) {
    return fewest_steps(parse(input));
}

/// Two more elements turn up on the first floor.
Answer part2(std::string_view input) {
    State state = parse(input);
    state.pairs.resize(state.pairs.size() + 2);
    return fewest_steps(std::move(state));
}

}  // namespace advent::day11
