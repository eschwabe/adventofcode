//! Day 1: Not Quite Lisp
//!
//! Each parenthesis is a step of +1 or -1, so the final floor is the sum of the steps.

pub fn part1(input: &str) -> Option<String> {
    Some(parse(input)?.iter().sum::<i32>().to_string())
}

pub fn part2(_input: &str) -> Option<String> {
    None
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
}
