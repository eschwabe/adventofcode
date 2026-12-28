#include "assembunny.h"

#include <algorithm>
#include <map>
#include <stdexcept>
#include <string>

#include "advent.h"

namespace advent {

Assembunny::Assembunny(std::string_view source) {
    for (const std::string_view line : lines(source)) {
        program_.push_back(parse_instruction(line));
    }
}

Assembunny::Operand Assembunny::parse_operand(std::string_view text) {
    if (text.size() == 1 && text[0] >= 'a' && text[0] <= 'd') {
        return Register{static_cast<std::size_t>(text[0] - 'a')};
    }
    return std::int64_t{to_number(text)};
}

Assembunny::Instruction Assembunny::parse_instruction(std::string_view line) {
    static const std::map<std::string_view, Op> kOps = {
        {"cpy", Op::kCpy}, {"inc", Op::kInc}, {"dec", Op::kDec},
        {"jnz", Op::kJnz}, {"tgl", Op::kTgl}, {"out", Op::kOut},
    };
    const std::vector<std::string_view> parts = words(line);
    const auto op = parts.empty() ? kOps.end() : kOps.find(parts[0]);
    if (op != kOps.end()) {
        const bool two_arguments = op->second == Op::kCpy || op->second == Op::kJnz;
        if (parts.size() == (two_arguments ? 3 : 2)) {
            return {.op = op->second,
                    .x = parse_operand(parts[1]),
                    .y = two_arguments ? parse_operand(parts[2]) : Operand{}};
        }
    }
    throw std::invalid_argument("not an instruction: " + std::string(line));
}

std::optional<std::int64_t> Assembunny::run() {
    while (position_ < program_.size()) {
        if (run_multiply_loop() || run_add_loop()) {
            continue;
        }
        const Instruction& instruction = program_[position_];
        std::int64_t offset = 1;
        switch (instruction.op) {
            // Toggling can leave a number where a register belongs. Those are skipped.
            case Op::kCpy:
                if (const auto* target = std::get_if<Register>(&instruction.y)) {
                    registers[target->index] = value(instruction.x);
                }
                break;
            case Op::kInc:
                if (const auto* target = std::get_if<Register>(&instruction.x)) {
                    ++registers[target->index];
                }
                break;
            case Op::kDec:
                if (const auto* target = std::get_if<Register>(&instruction.x)) {
                    --registers[target->index];
                }
                break;
            case Op::kJnz:
                if (value(instruction.x) != 0) {
                    offset = value(instruction.y);
                }
                break;
            case Op::kTgl:
                toggle(value(instruction.x));
                break;
            case Op::kOut:
                ++position_;
                return value(instruction.x);
        }
        // A jump to before the start wraps around to a huge position, which also ends the program.
        position_ += static_cast<std::size_t>(offset);
    }
    return std::nullopt;
}

bool Assembunny::can_toggle() const {
    return std::ranges::any_of(program_, [](const Instruction& i) { return i.op == Op::kTgl; });
}

std::int64_t Assembunny::value(const Operand& operand) const {
    if (const auto* source = std::get_if<Register>(&operand)) {
        return registers[source->index];
    }
    return std::get<std::int64_t>(operand);
}

bool Assembunny::is(std::size_t at, Op op, const Operand& x) const {
    return at < program_.size() && program_[at].op == op && program_[at].x == x;
}

bool Assembunny::is_jump(std::size_t at, const Operand& x, std::int64_t offset) const {
    return is(at, Op::kJnz, x) && program_[at].y == Operand{offset};
}

std::optional<Assembunny::AddLoop> Assembunny::add_loop(std::size_t at) const {
    if (at + 2 >= program_.size() || program_[at].op != Op::kInc) {
        return std::nullopt;
    }
    const auto* total = std::get_if<Register>(&program_[at].x);
    const auto* counter = std::get_if<Register>(&program_[at + 1].x);
    if (total == nullptr || counter == nullptr || *total == *counter ||
        !is(at + 1, Op::kDec, *counter) || !is_jump(at + 2, *counter, -2)) {
        return std::nullopt;
    }
    return AddLoop{.total = *total, .counter = *counter};
}

/// Runs a whole `add_loop` in one go, if there is one here.
bool Assembunny::run_add_loop() {
    const auto loop = add_loop(position_);
    if (!loop || registers[loop->counter.index] <= 0) {
        return false;
    }
    registers[loop->total.index] += registers[loop->counter.index];
    registers[loop->counter.index] = 0;
    position_ += 3;
    return true;
}

/// Runs a whole multiplication in one go, if there is one here: `cpy factor counter`, an
/// `add_loop`, `dec times`, `jnz times -5`.
bool Assembunny::run_multiply_loop() {
    if (program_[position_].op != Op::kCpy || position_ + 5 >= program_.size()) {
        return false;
    }
    const auto loop = add_loop(position_ + 1);
    const auto* times = std::get_if<Register>(&program_[position_ + 4].x);
    if (!loop || times == nullptr || program_[position_].y != Operand{loop->counter} ||
        !is(position_ + 4, Op::kDec, *times) || !is_jump(position_ + 5, *times, -5)) {
        return false;
    }
    // The shortcut only holds if the loop doesn't change its own factor or count.
    const Operand& factor = program_[position_].x;
    const bool independent = *times != loop->total && *times != loop->counter &&
                             factor != Operand{loop->total} && factor != Operand{loop->counter} &&
                             factor != Operand{*times};
    if (!independent || value(factor) <= 0 || registers[times->index] <= 0) {
        return false;
    }
    registers[loop->total.index] += value(factor) * registers[times->index];
    registers[loop->counter.index] = 0;
    registers[times->index] = 0;
    position_ += 6;
    return true;
}

void Assembunny::toggle(std::int64_t offset) {
    const std::size_t target = position_ + static_cast<std::size_t>(offset);
    if (target >= program_.size()) {
        return;
    }
    Op& op = program_[target].op;
    switch (op) {
        case Op::kInc:
            op = Op::kDec;
            break;
        case Op::kDec:
        case Op::kTgl:
        case Op::kOut:
            op = Op::kInc;
            break;
        case Op::kJnz:
            op = Op::kCpy;
            break;
        case Op::kCpy:
            op = Op::kJnz;
            break;
    }
}

}  // namespace advent
