//! Day 2: Fulminating Farmland
//!
//! The waypoints repeat every six colors, so each move depends only on the
//! current and next color: their cyclic offset, or a full cycle if they match.

const COLORS: &str = "roygbv";

/// Convert each color in the program to its position in the repeating pattern.
fn parse(input: &str) -> Vec<usize> {
    input
        .trim()
        .chars()
        .map(|color| {
            COLORS
                .find(color)
                .unwrap_or_else(|| panic!("unknown color {color:?}"))
        })
        .collect()
}

/// Distance from one color to the next waypoint of another, always at least 1.
fn distance(from: usize, to: usize) -> usize {
    match (to + COLORS.len() - from) % COLORS.len() {
        0 => COLORS.len(),
        offset => offset,
    }
}

/// Total distance traveled when starting at red and following the program.
fn total_distance(program: &[usize]) -> usize {
    let mut position = 0;
    let mut total = 0;
    for &target in program {
        total += distance(position, target);
        position = target;
    }
    total
}

pub fn part1(input: &str) -> Option<String> {
    Some(total_distance(&parse(input)).to_string())
}

/// The furthest move is always to the same color, then to the one just before
/// it in the pattern, and so on. Starting at red, that uses up each color in
/// turn going backwards: r, v, b, g, y, o.
pub fn part2(input: &str) -> Option<String> {
    let mut program = parse(input);
    program.sort_by_key(|&color| (COLORS.len() - color) % COLORS.len());
    Some(total_distance(&program).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Solve each line of an example file as a separate program.
    fn solve_lines(input: &str, solve: fn(&str) -> Option<String>) -> Vec<String> {
        input.lines().filter_map(solve).collect()
    }

    #[test]
    fn part1_examples() {
        let Some(input) = crate::example("2-test.txt") else {
            return;
        };
        assert_eq!(solve_lines(&input, part1), ["16", "11", "30", "35"]);
    }

    #[test]
    fn part2_examples() {
        let Some(input) = crate::example("2-2-test.txt") else {
            return;
        };
        assert_eq!(solve_lines(&input, part2), ["32", "33", "55", "103"]);
    }
}
