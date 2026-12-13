//! Day 11: Sprawling Warehouse
//!
//! Interpret a one-register program whose instructions may each carry a condition.

const ITEM: i64 = 2026;

pub fn part1(input: &str) -> Option<String> {
    let program = parse(input)?;
    Some(run(&program, ITEM).to_string())
}

pub fn part2(_input: &str) -> Option<String> {
    None
}

#[derive(Debug, Clone, Copy)]
enum Operation {
    /// `acc = acc + X`
    Add(i64),
    /// `acc = X - acc`
    SubtractFrom(i64),
}

#[derive(Debug, Clone, Copy)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

fn parse(input: &str) -> Option<Vec<Instruction>> {
    input.lines().map(parse_instruction).collect()
}

fn parse_instruction(line: &str) -> Option<Instruction> {
    let (operation, condition) = match line.split_once(" if ") {
        Some((operation, condition)) => (operation, Some(parse_condition(condition)?)),
        None => (line, None),
    };
    Some(Instruction {
        operation: parse_operation(operation)?,
        condition,
    })
}

fn parse_operation(text: &str) -> Option<Operation> {
    let expression = text.strip_prefix("acc = ")?;
    if let Some(x) = expression.strip_prefix("acc + ") {
        x.parse().ok().map(Operation::Add)
    } else {
        let x = expression.strip_suffix(" - acc")?;
        x.parse().ok().map(Operation::SubtractFrom)
    }
}

fn parse_condition(text: &str) -> Option<Condition> {
    if let Some(limit) = text.strip_prefix("acc < ") {
        limit.parse().ok().map(Condition::LessThan)
    } else {
        let limit = text.strip_prefix("acc > ")?;
        limit.parse().ok().map(Condition::GreaterThan)
    }
}

fn run(program: &[Instruction], start: i64) -> i64 {
    program
        .iter()
        .fold(start, |acc, instruction| instruction.execute(acc))
}

impl Instruction {
    fn execute(self, acc: i64) -> i64 {
        let applies = match self.condition {
            None => true,
            Some(Condition::LessThan(limit)) => acc < limit,
            Some(Condition::GreaterThan(limit)) => acc > limit,
        };
        if !applies {
            return acc;
        }
        match self.operation {
            Operation::Add(x) => acc + x,
            Operation::SubtractFrom(x) => x - acc,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("11-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("3545"));
    }

    #[test]
    fn unconditional_instructions() {
        let Some(input) = crate::example("11-2-test.txt") else {
            return;
        };
        let program = parse(&input).unwrap();
        assert_eq!(run(&program[..1], 11), 8);
        assert_eq!(run(&program, 11), 85);
    }

    #[test]
    fn condition_is_strict() {
        let Some(input) = crate::example("11-3-test.txt") else {
            return;
        };
        let program = parse(&input).unwrap();
        assert_eq!(run(&program, 90), 100);
        assert_eq!(run(&program, 100), 100);
    }
}
