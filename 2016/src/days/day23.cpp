// Day 23: Safe Cracking
//
// The program works out a factorial by adding ones. The assembunny computer spots its
// multiplication loops, which is what makes part 2 finish quickly.
#include "assembunny.h"
#include "days/days.h"

namespace advent::day23 {
namespace {

Answer safe_code(std::string_view input, std::int64_t eggs) {
    Assembunny computer(input);
    computer.registers[0] = eggs;
    computer.run();
    return std::to_string(computer.registers[0]);
}

}  // namespace

Answer part1(std::string_view input) {
    return safe_code(input, 7);
}

Answer part2(std::string_view input) {
    return safe_code(input, 12);
}

}  // namespace advent::day23
