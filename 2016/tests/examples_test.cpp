// Checks each day against the examples in its puzzle description, which are in `examples/`.
// Use only the puzzle's own examples. Day 25 has none.
#include <exception>
#include <functional>
#include <iostream>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "advent.h"
#include "days/days.h"
#include "md5.h"

namespace {

using advent::Answer;
using Solve = std::function<Answer(std::string_view input)>;

std::string example(std::string_view name) {
    return advent::read_file(advent::example_path(name));
}

/// Counts and reports the checks.
class Checker {
  public:
    void check(std::string_view label, const Answer& actual, std::string_view expected) {
        ++checks_;
        if (actual != expected) {
            ++failures_;
            std::cout << "FAIL " << label << ": got " << actual.value_or("no answer")
                      << ", expected " << expected << '\n';
        }
    }

    /// The whole example file is one input.
    void check_example(std::string_view name, const Solve& solve, std::string_view expected) {
        check(name, solve(example(name)), expected);
    }

    /// Each line of the example file is an input of its own.
    void check_lines(std::string_view name, const Solve& solve,
                     const std::vector<std::string_view>& expected) {
        const std::string text = example(name);
        const std::vector<std::string_view> inputs = advent::lines(text);
        check(std::string(name) + " lines", std::to_string(inputs.size()),
              std::to_string(expected.size()));
        for (std::size_t i = 0; i < std::min(inputs.size(), expected.size()); ++i) {
            check(std::string(name) + " " + std::string(inputs[i]), solve(inputs[i]), expected[i]);
        }
    }

    /// Prints the totals and returns the exit code.
    [[nodiscard]] int finish() const {
        std::cout << checks_ - failures_ << " of " << checks_ << " checks passed\n";
        return failures_ == 0 ? 0 : 1;
    }

  private:
    int checks_ = 0;
    int failures_ = 0;
};

/// The parts of the answers that some examples describe, as text.
template <typename Number>
Answer text(const std::optional<Number>& number) {
    return number ? Answer(std::to_string(*number)) : std::nullopt;
}

/// Test vectors from RFC 1321. The last two need a second block.
void check_md5(Checker& checker) {
    const std::vector<std::pair<std::string, std::string_view>> digests = {
        {"", "d41d8cd98f00b204e9800998ecf8427e"},
        {"abc", "900150983cd24fb0d6963f7d28e17f72"},
        {"abcdefghijklmnopqrstuvwxyz", "c3fcd3d76192e4007dfb496cca67e13b"},
        {"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
         "d174ab98d277d9f5a5611c2c9f419d9f"},
        {"12345678901234567890123456789012345678901234567890123456789012345678901234567890",
         "57edf4a22be3c955ac49da2e2107b67a"},
    };
    for (const auto& [message, digest] : digests) {
        checker.check("md5 " + message, advent::to_hex(advent::md5(message)), digest);
    }
}

void check_days_1_to_9(Checker& checker) {
    using namespace advent;  // NOLINT(google-build-using-namespace)
    checker.check_lines("1-test.txt", day01::part1, {"5", "2", "12"});
    checker.check_example("1-2-test.txt", day01::part2, "4");
    checker.check_example("2-test.txt", day02::part1, "1985");
    checker.check_example("2-test.txt", day02::part2, "5DB3");
    checker.check_example("3-test.txt", day03::part1, "0");
    checker.check_example("3-2-test.txt", day03::part2, "6");
    checker.check_example("4-test.txt", day04::part1, "1514");
    checker.check_example(
        "4-2-test.txt",
        [](std::string_view input) {
            const std::string_view room = trim(input);
            const std::size_t dash = room.rfind('-');
            return day04::decrypt(room.substr(0, dash), to_number(room.substr(dash + 1)));
        },
        "very encrypted name");
    checker.check_example("5-test.txt", day05::part1, "18f47a30");
    checker.check_example("5-test.txt", day05::part2, "05ace8e3");
    checker.check_example("6-test.txt", day06::part1, "easter");
    checker.check_example("6-test.txt", day06::part2, "advent");
    checker.check_lines("7-test.txt", day07::part1, {"1", "0", "0", "1"});
    checker.check_lines("7-2-test.txt", day07::part2, {"1", "0", "1", "1"});
    checker.check_example("8-test.txt", day08::part1, "6");
    checker.check_lines("9-test.txt", day09::part1, {"6", "7", "9", "11", "6", "18"});
    checker.check_lines("9-2-test.txt", day09::part2, {"9", "20", "241920", "445"});
}

void check_days_10_to_19(Checker& checker) {
    using namespace advent;  // NOLINT(google-build-using-namespace)
    checker.check_example(
        "10-test.txt",
        [](std::string_view input) { return text(day10::comparing_bot(input, 2, 5)); }, "2");
    checker.check_example("11-test.txt", day11::part1, "11");
    checker.check_example("12-test.txt", day12::part1, "42");
    checker.check_example(
        "13-test.txt",
        [](std::string_view input) { return text(day13::fewest_steps(input, {.x = 7, .y = 4})); },
        "11");
    checker.check_example("14-test.txt", day14::part1, "22728");
    checker.check_example("14-test.txt", day14::part2, "22551");
    checker.check_example("15-test.txt", day15::part1, "5");
    checker.check_example(
        "16-test.txt", [](std::string_view input) { return day16::checksum(input, 20); }, "01100");
    checker.check_lines("17-test.txt", day17::part1,
                        {"DDRRRD", "DDUDRLRRUDRD", "DRURDRUDDLLDLUURRDULRLDUUDDDRR"});
    checker.check_lines("17-test.txt", day17::part2, {"370", "492", "830"});
    checker.check_example(
        "18-test.txt",
        [](std::string_view input) { return std::to_string(day18::safe_tiles(input, 10)); }, "38");
    checker.check_example("19-test.txt", day19::part1, "3");
    checker.check_example("19-test.txt", day19::part2, "2");
}

void check_days_20_to_24(Checker& checker) {
    using namespace advent;  // NOLINT(google-build-using-namespace)
    checker.check_example(
        "20-test.txt", [](std::string_view input) { return text(day20::allowed(input, 9).lowest); },
        "3");
    checker.check_example(
        "20-test.txt",
        [](std::string_view input) { return std::to_string(day20::allowed(input, 9).count); }, "2");
    checker.check_example(
        "21-test.txt", [](std::string_view input) { return day21::scramble(input, "abcde"); },
        "decab");
    checker.check_example("22-test.txt", day22::part2, "7");
    checker.check_example("23-test.txt", day23::part1, "3");
    checker.check_example("24-test.txt", day24::part1, "14");
}

}  // namespace

int main() {
    Checker checker;
    try {
        check_md5(checker);
        check_days_1_to_9(checker);
        check_days_10_to_19(checker);
        check_days_20_to_24(checker);
    } catch (const std::exception& error) {
        checker.check("examples", std::nullopt, error.what());
    }
    return checker.finish();
}
