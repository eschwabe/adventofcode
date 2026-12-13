//! Day 3: Foggy Forest
//!
//! One edge fixes a square: turning it 90 degrees gives the other two corners.
//! Exactly one of a square's four edges, followed clockwise, points rightwards
//! and not upwards, so only using those edges counts each square once.

use std::collections::HashSet;

/// Returns the (row, column) of every tree.
fn parse(input: &str) -> HashSet<(i32, i32)> {
    (0..)
        .zip(input.lines())
        .flat_map(|(row, line)| {
            (0..)
                .zip(line.bytes())
                .filter(|&(_, cell)| cell == b'#')
                .map(move |(col, _)| (row, col))
        })
        .collect()
}

/// Counts the squares whose rightward edge drops by a number of rows that
/// `allowed` accepts.
fn count_squares(trees: &HashSet<(i32, i32)>, allowed: impl Fn(i32) -> bool) -> usize {
    trees
        .iter()
        .map(|&(row, col)| {
            trees
                .iter()
                .map(|&(other_row, other_col)| (other_row - row, other_col - col))
                .filter(|&(down, right)| down >= 0 && right > 0 && allowed(down))
                .filter(|&(down, right)| {
                    trees.contains(&(row + right, col - down))
                        && trees.contains(&(row + down + right, col + right - down))
                })
                .count()
        })
        .sum()
}

pub fn part1(input: &str) -> Option<String> {
    let grid_aligned = |down| down == 0;
    Some(count_squares(&parse(input), grid_aligned).to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let any_rotation = |_| true;
    Some(count_squares(&parse(input), any_rotation).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(part: fn(&str) -> Option<String>, examples: &[(&str, &str)]) {
        for &(name, expected) in examples {
            let Some(input) = crate::example(name) else {
                continue;
            };
            assert_eq!(part(&input).as_deref(), Some(expected), "{name}");
        }
    }

    #[test]
    fn part1_examples() {
        check(
            part1,
            &[
                ("3-test.txt", "1"),
                ("3-2-test.txt", "1"),
                ("3-3-test.txt", "1"),
                ("3-4-test.txt", "1"),
                ("3-5-test.txt", "2"),
                ("3-6-test.txt", "2"),
                ("3-7-test.txt", "2"),
                ("3-8-test.txt", "2"),
                ("3-9-test.txt", "5"),
                ("3-10-test.txt", "30"),
            ],
        );
    }

    #[test]
    fn part2_examples() {
        check(
            part2,
            &[
                ("3-11-test.txt", "1"),
                ("3-12-test.txt", "1"),
                ("3-13-test.txt", "1"),
                ("3-14-test.txt", "1"),
                ("3-15-test.txt", "6"),
                ("3-16-test.txt", "6"),
                ("3-17-test.txt", "5"),
                ("3-18-test.txt", "196"),
            ],
        );
    }
}
