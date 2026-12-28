// The assembunny computer used by days 12, 23 and 25.
#pragma once

#include <array>
#include <cstddef>
#include <cstdint>
#include <optional>
#include <string_view>
#include <variant>
#include <vector>

namespace advent {

/// The values of a, b, c and d.
using Registers = std::array<std::int64_t, 4>;

class Assembunny {
  public:
    explicit Assembunny(std::string_view source);

    /// Runs until the program ends, or until it transmits a value, which is returned. Call it again
    /// to carry on from there.
    std::optional<std::int64_t> run();

    /// Whether the program can change its own instructions.
    [[nodiscard]] bool can_toggle() const;

    /// The next instruction to run.
    [[nodiscard]] std::size_t position() const {
        return position_;
    }

    Registers registers{};

  private:
    enum class Op : std::uint8_t { kCpy, kInc, kDec, kJnz, kTgl, kOut };

    /// The index of a register.
    struct Register {
        std::size_t index;
        friend bool operator==(const Register&, const Register&) = default;
    };

    using Operand = std::variant<Register, std::int64_t>;

    struct Instruction {
        Op op;
        Operand x;
        Operand y;  // Unused by instructions with one argument.
    };

    /// A loop that adds one register to another: `inc total`, `dec counter`, `jnz counter -2`.
    struct AddLoop {
        Register total;
        Register counter;
    };

    static Operand parse_operand(std::string_view text);
    static Instruction parse_instruction(std::string_view line);

    [[nodiscard]] std::int64_t value(const Operand& operand) const;
    [[nodiscard]] bool is(std::size_t at, Op op, const Operand& x) const;
    [[nodiscard]] bool is_jump(std::size_t at, const Operand& x, std::int64_t offset) const;
    [[nodiscard]] std::optional<AddLoop> add_loop(std::size_t at) const;

    bool run_add_loop();
    bool run_multiply_loop();
    void toggle(std::int64_t offset);

    std::vector<Instruction> program_;
    std::size_t position_ = 0;
};

}  // namespace advent
