// Runs one part of a day, or checks every day against the accepted answers.
#include <chrono>
#include <cstddef>
#include <exception>
#include <filesystem>
#include <iomanip>
#include <iostream>
#include <string>
#include <string_view>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace {

using advent::Answer;

constexpr std::string_view kUsage = "Usage: advent <day> <part> [input_file]\n       advent verify";

int fail(std::string_view message) {
    std::cerr << message << '\n';
    return 1;
}

int run(int day, int part, const std::filesystem::path& file) {
    const auto& days = advent::days();
    if (day < 1 || static_cast<std::size_t>(day) > days.size()) {
        return fail("There is no day " + std::to_string(day));
    }
    const auto& parts = days[static_cast<std::size_t>(day - 1)];
    if (part < 1 || static_cast<std::size_t>(part) > parts.size()) {
        return fail("Day " + std::to_string(day) + " has no part " + std::to_string(part) +
                    " to solve");
    }
    const std::string input = advent::read_file(file);
    const Answer answer = parts[static_cast<std::size_t>(part - 1)](input);
    const std::string label = "Day " + std::to_string(day) + " Part " + std::to_string(part) + ": ";
    if (!answer) {
        return fail(label + "no answer found");
    }
    std::cout << label << *answer << '\n';
    return 0;
}

/// Compares one result with the accepted answer. "pass" is the only good outcome.
std::string status(const Answer& actual, std::string_view expected) {
    if (!actual) {
        return "FAIL: no answer found";
    }
    if (expected.empty()) {
        return "MISSING accepted answer (got " + *actual + ")";
    }
    if (*actual != expected) {
        return "FAIL: got " + *actual + ", expected " + std::string(expected);
    }
    return "pass";
}

/// Runs every day against its real input. Fails on any wrong or missing result.
int verify() {
    using Clock = std::chrono::steady_clock;
    int problems = 0;
    for (std::size_t index = 0; index < advent::days().size(); ++index) {
        const std::string day = std::to_string(index + 1);
        const auto input_file = advent::input_path(day + ".txt");
        const auto answers_file = advent::input_path(day + "-answers.txt");
        if (!std::filesystem::exists(input_file)) {
            std::cout << "Day " << std::setw(2) << day << ": MISSING input\n";
            ++problems;
            continue;
        }
        const std::string input = advent::read_file(input_file);
        const std::string answers =
            std::filesystem::exists(answers_file) ? advent::read_file(answers_file) : "";
        const std::vector<std::string_view> expected = advent::lines(answers);

        const auto& parts = advent::days()[index];
        for (std::size_t part = 0; part < parts.size(); ++part) {
            const auto start = Clock::now();
            const Answer actual = parts[part](input);
            const std::chrono::duration<double, std::milli> elapsed = Clock::now() - start;
            const std::string result =
                status(actual, part < expected.size() ? expected[part] : std::string_view{});
            if (result != "pass") {
                ++problems;
            }
            std::cout << "Day " << std::setw(2) << day << " Part " << part + 1 << ": " << result
                      << " [" << std::fixed << std::setprecision(1) << elapsed.count() << "ms]\n"
                      << std::flush;
        }
    }
    return problems == 0 ? 0 : fail(std::to_string(problems) + " result(s) not verified");
}

}  // namespace

int main(int argc, char** argv) {
    try {
        const std::vector<std::string_view> args(argv + 1, argv + argc);
        if (args.size() == 1 && args[0] == "verify") {
            return verify();
        }
        if (args.size() == 2 || args.size() == 3) {
            const auto file = args.size() == 3 ? std::filesystem::path(args[2])
                                               : advent::input_path(std::string(args[0]) + ".txt");
            return run(advent::to_number(args[0]), advent::to_number(args[1]), file);
        }
        return fail(kUsage);
    } catch (const std::exception& error) {
        return fail(std::string("Error: ") + error.what());
    }
}
