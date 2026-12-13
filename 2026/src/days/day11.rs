//! Day 11: Sprawling Warehouse
//!
//! Interpret a one-register program whose instructions may each carry a condition.
//! To find every start value that gives a known result, walk the program backwards,
//! keeping the possible accumulator values as ranges because there can be very many.
//!
//! Values are assumed to fit in an `i64`, which the puzzle doesn't promise.

use std::ops::Range;

const ITEM: i64 = 2026;

pub fn part1(input: &str) -> Option<String> {
    let program = parse(input)?;
    Some(run(&program, ITEM).to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let program = parse(input)?;
    let count: i64 = starts_producing(&program, ITEM)
        .iter()
        .map(|range| range.end - range.start)
        .sum();
    Some(count.to_string())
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

/// Every start value for which the program ends with `result`, as sorted,
/// non-overlapping ranges.
fn starts_producing(program: &[Instruction], result: i64) -> Vec<Range<i64>> {
    let target = result..result + 1;
    program
        .iter()
        .rev()
        .fold(vec![target], |after, instruction| {
            let before = after
                .iter()
                .flat_map(|range| instruction.inputs_producing(range))
                .collect();
            merge(before)
        })
}

/// Sort ranges and join those that touch or overlap.
fn merge(mut ranges: Vec<Range<i64>>) -> Vec<Range<i64>> {
    ranges.sort_unstable_by_key(|range| range.start);
    let mut merged: Vec<Range<i64>> = Vec::new();
    for range in ranges {
        match merged.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => merged.push(range),
        }
    }
    merged
}

fn intersect(a: &Range<i64>, b: &Range<i64>) -> Range<i64> {
    a.start.max(b.start)..a.end.min(b.end)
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

    /// The accumulator values that this instruction turns into a value in `outputs`:
    /// those it changes, and those its condition leaves alone.
    fn inputs_producing(self, outputs: &Range<i64>) -> impl Iterator<Item = Range<i64>> {
        let undone = match self.operation {
            Operation::Add(x) => outputs.start - x..outputs.end - x,
            // Negating flips the range, so the exclusive end moves to the other side.
            Operation::SubtractFrom(x) => x - outputs.end + 1..x - outputs.start + 1,
        };
        let (applies, skips) = match self.condition {
            None => (i64::MIN..i64::MAX, 0..0),
            Some(Condition::LessThan(limit)) => (i64::MIN..limit, limit..i64::MAX),
            Some(Condition::GreaterThan(limit)) => (limit + 1..i64::MAX, i64::MIN..limit + 1),
        };
        [intersect(&undone, &applies), intersect(outputs, &skips)]
            .into_iter()
            .filter(|range| !range.is_empty())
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
    fn part2_example() {
        let Some(input) = crate::example("11-test.txt") else {
            return;
        };
        assert_eq!(part2(&input).as_deref(), Some("40"));
    }

    #[test]
    fn part2_example_locations() {
        let (Some(input), Some(listed)) = (
            crate::example("11-test.txt"),
            crate::example("11-4-test.txt"),
        ) else {
            return;
        };
        let expected: Vec<i64> = listed
            .split([',', '\n'])
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(|id| id.parse().unwrap())
            .collect();
        let program = parse(&input).unwrap();
        let found: Vec<i64> = starts_producing(&program, ITEM)
            .into_iter()
            .flatten()
            .collect();
        assert_eq!(found, expected);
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
