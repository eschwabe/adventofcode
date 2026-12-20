//! Day 23: Opening the Turing Lock
//!
//! The program finishes within a few thousand steps, so simulate it directly. The puzzle sets no
//! upper limit on register values, so overflow is checked.

pub fn part1(input: &str) -> Option<String> {
    let [_, b] = run(&parse(input)?, [0, 0])?;
    Some(b.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let [_, b] = run(&parse(input)?, [1, 0])?;
    Some(b.to_string())
}

/// Register values, indexed by `Register`.
type Registers = [u64; 2];

#[derive(Clone, Copy)]
enum Register {
    A,
    B,
}

#[derive(Clone, Copy)]
enum Instruction {
    Half(Register),
    Triple(Register),
    Increment(Register),
    Jump(isize),
    JumpIfEven(Register, isize),
    JumpIfOne(Register, isize),
}

fn parse(input: &str) -> Option<Vec<Instruction>> {
    input.lines().map(parse_instruction).collect()
}

fn parse_instruction(line: &str) -> Option<Instruction> {
    let (name, args) = line.trim().split_once(' ')?;
    Some(match name {
        "hlf" => Instruction::Half(parse_register(args)?),
        "tpl" => Instruction::Triple(parse_register(args)?),
        "inc" => Instruction::Increment(parse_register(args)?),
        "jmp" => Instruction::Jump(args.parse().ok()?),
        "jie" | "jio" => {
            let (register, offset) = args.split_once(", ")?;
            let register = parse_register(register)?;
            let offset = offset.parse().ok()?;
            if name == "jie" {
                Instruction::JumpIfEven(register, offset)
            } else {
                Instruction::JumpIfOne(register, offset)
            }
        }
        _ => return None,
    })
}

fn parse_register(name: &str) -> Option<Register> {
    match name {
        "a" => Some(Register::A),
        "b" => Some(Register::B),
        _ => None,
    }
}

/// Run until execution leaves the program, returning the final registers.
///
/// Returns `None` if a register overflows. A program that loops forever never returns; the
/// puzzle implies that its program finishes.
fn run(program: &[Instruction], mut registers: Registers) -> Option<Registers> {
    let mut position = 0_usize;
    while let Some(&instruction) = program.get(position) {
        let mut offset = 1;
        match instruction {
            Instruction::Half(r) => registers[r as usize] /= 2,
            Instruction::Triple(r) => {
                registers[r as usize] = registers[r as usize].checked_mul(3)?;
            }
            Instruction::Increment(r) => {
                registers[r as usize] = registers[r as usize].checked_add(1)?;
            }
            Instruction::Jump(by) => offset = by,
            Instruction::JumpIfEven(r, by) => {
                if registers[r as usize].is_multiple_of(2) {
                    offset = by;
                }
            }
            Instruction::JumpIfOne(r, by) => {
                if registers[r as usize] == 1 {
                    offset = by;
                }
            }
        }
        // Jumping to before the first instruction also leaves the program.
        let Some(next) = position.checked_add_signed(offset) else {
            break;
        };
        position = next;
    }
    Some(registers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_program() {
        let Some(input) = crate::example("23-test.txt") else {
            return;
        };
        let program = parse(&input).expect("example should parse");
        assert_eq!(run(&program, [0, 0]), Some([2, 0]));
        // Starting at 1 means the jump isn't taken.
        assert_eq!(run(&program, [1, 0]), Some([7, 0]));
        assert_eq!(part1(&input).as_deref(), Some("0"));
    }
}
