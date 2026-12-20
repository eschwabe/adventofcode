//! Day 1: Not Quite Lisp
//!
//! Each parenthesis is a step of +1 or -1, so the final floor is the sum of the steps.
//! The basement is first entered where the running sum first drops below zero.

pub fn part1(input: &str) -> Option<String> {
    Some(parse(input)?.iter().sum::<i32>().to_string())
}

/// `None` if the instructions never lead to the basement.
pub fn part2(input: &str) -> Option<String> {
    let mut floor = 0;
    let index = parse(input)?.iter().position(|step| {
        floor += step;
        floor < 0
    })?;
    Some((index + 1).to_string())
}

/// The floor change made by each instruction.
fn parse(input: &str) -> Option<Vec<i32>> {
    input
        .trim_end()
        .chars()
        .map(|c| match c {
            '(' => Some(1),
            ')' => Some(-1),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each line of the example file is an input and its expected answer.
    fn check_examples(name: &str, solve: fn(&str) -> Option<String>) {
        let Some(examples) = crate::example(name) else {
            return;
        };
        for line in examples.lines() {
            let (input, expected) = line.split_once(' ').expect("input and expected answer");
            assert_eq!(solve(input).as_deref(), Some(expected), "input {input}");
        }
    }

    #[test]
    fn part1_examples() {
        check_examples("1-test.txt", part1);
    }

    #[test]
    fn part2_examples() {
        check_examples("1-2-test.txt", part2);
    }
}
