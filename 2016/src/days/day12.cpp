// Day 12: Leonardo's Monorail
//
// Run the program on the assembunny computer, which takes care of the slow addition loops.
#include "assembunny.h"
#include "days/days.h"

namespace advent::day12 {
namespace {

Answer password(std::string_view input, const Registers& registers) {
    Assembunny computer(input);
    computer.registers = registers;
    computer.run();
    return std::to_string(computer.registers[0]);
}

}  // namespace

Answer part1(std::string_view input) {
    return password(input, {});
}

Answer part2(std::string_view input) {
    return password(input, {0, 0, 1, 0});
}

}  // namespace advent::day12
