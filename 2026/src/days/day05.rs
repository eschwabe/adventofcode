//! Day 5: Rhythmic Factory
//!
//! Breadth-first search over displayed values: each round presses every button on
//! the values first seen in the previous round, so each value is expanded only once.

use std::collections::HashSet;

/// Largest value that fits on the four-digit screen in part 2.
const MAX_DISPLAY: u64 = 9999;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Button {
    Append(String),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, value: u64) -> u64 {
        match self {
            Button::Append(digits) => to_value(&format!("{value}{digits}")),
            Button::Multiply(factor) => value.checked_mul(*factor).expect("value overflows u64"),
            Button::Divide(divisor) => value / divisor,
            Button::Replace(from, to) => to_value(&value.to_string().replace(from, to)),
            Button::Octal => to_value(&format!("{value:o}")),
            Button::Backspace => value / 10,
        }
    }
}

/// Reads displayed digits as a number, which also drops any leading zeros.
fn to_value(digits: &str) -> u64 {
    digits.parse().expect("display should hold a u64")
}

fn parse(input: &str) -> Vec<Button> {
    input.split_whitespace().map(parse_button).collect()
}

fn parse_button(token: &str) -> Button {
    let label = token
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .expect("button should be wrapped in brackets");

    if label == "oct" {
        Button::Octal
    } else if label == "bksp" {
        Button::Backspace
    } else if let Some(factor) = label.strip_prefix('*') {
        Button::Multiply(factor.parse().expect("factor should be a number"))
    } else if let Some(divisor) = label.strip_prefix('/') {
        Button::Divide(divisor.parse().expect("divisor should be a number"))
    } else if let Some((from, to)) = label.split_once("->") {
        Button::Replace(from.to_string(), to.to_string())
    } else {
        Button::Append(label.to_string())
    }
}

/// Every value reachable from 0 in at most `max_presses` presses, including 0 itself.
/// A press that would show more than `max_value` does nothing.
fn reachable(buttons: &[Button], max_presses: usize, max_value: u64) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..max_presses {
        let mut next = Vec::new();
        for &value in &frontier {
            for button in buttons {
                let result = button.press(value);
                if result <= max_value && seen.insert(result) {
                    next.push(result);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }
    seen
}

pub fn part1(input: &str) -> Option<String> {
    let sum: u64 = reachable(&parse(input), 3, u64::MAX).iter().sum();
    Some(sum.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let sum: u64 = reachable(&parse(input), usize::MAX, MAX_DISPLAY)
        .iter()
        .sum();
    Some(sum.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replace(from: &str, to: &str) -> Button {
        Button::Replace(from.to_string(), to.to_string())
    }

    /// Asserts the values shown after each successive press of one button.
    fn assert_presses(button: Button, start: u64, expected: &[u64]) {
        let mut value = start;
        for &next in expected {
            value = button.press(value);
            assert_eq!(value, next, "{button:?} from {start}");
        }
    }

    #[test]
    fn button_examples() {
        assert_presses(Button::Append("3".to_string()), 0, &[3, 33]);
        assert_presses(Button::Multiply(11), 0, &[0]);
        assert_presses(Button::Multiply(11), 123, &[1353]);
        assert_presses(Button::Divide(7), 118, &[16, 2]);
        assert_presses(replace("1", "8"), 101, &[808]);
        assert_presses(replace("0", "8"), 0, &[8]);
        assert_presses(Button::Octal, 123, &[173, 255]);
        assert_presses(Button::Backspace, 26, &[2, 0, 0]);
    }

    #[test]
    fn parses_every_button_kind() {
        let buttons = parse("[12] [*3] [/4] [5->67] [oct] [bksp]\n");
        let expected = [
            Button::Append("12".to_string()),
            Button::Multiply(3),
            Button::Divide(4),
            replace("5", "67"),
            Button::Octal,
            Button::Backspace,
        ];
        assert_eq!(buttons, expected);
    }

    #[test]
    fn reachable_example() {
        let (Some(input), Some(listing)) =
            (crate::example("5-test.txt"), crate::example("5-2-test.txt"))
        else {
            return;
        };
        let expected: HashSet<u64> = listing
            .lines()
            .map(|line| line.split_once(':').unwrap().0.parse().unwrap())
            .collect();
        assert_eq!(reachable(&parse(&input), 3, u64::MAX), expected);
    }

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("5-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("4268"));
    }

    #[test]
    fn press_exceeding_four_digits_does_nothing() {
        let buttons = [Button::Append("4096".to_string()), Button::Multiply(2)];
        assert_eq!(
            reachable(&buttons, usize::MAX, MAX_DISPLAY),
            HashSet::from([0, 4096, 8192])
        );
    }

    #[test]
    fn part2_example() {
        let Some(input) = crate::example("5-test.txt") else {
            return;
        };
        assert_eq!(part2(&input).as_deref(), Some("35332647"));
    }
}
