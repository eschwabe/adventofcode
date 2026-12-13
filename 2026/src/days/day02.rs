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

pub fn part1(input: &str) -> Option<String> {
    let mut position = 0; // the robot starts at red
    let mut total = 0;
    for target in parse(input) {
        total += distance(position, target);
        position = target;
    }
    Some(total.to_string())
}

pub fn part2(_input: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example programs appear only inline in the puzzle's prose, so read
    /// them from the local puzzle text: each follows "program" or "program of".
    fn example_programs(puzzle: &str) -> Vec<&str> {
        puzzle
            .split("program ")
            .filter_map(|text| {
                let quoted = text.strip_prefix("of ").unwrap_or(text).strip_prefix('`')?;
                quoted.split('`').next()
            })
            .collect()
    }

    #[test]
    fn part1_examples() {
        let Some(puzzle) = crate::example("2-puzzle.md") else {
            return;
        };
        let distances: Vec<_> = example_programs(&puzzle).into_iter().map(part1).collect();
        let expected = ["16", "11", "30", "35"].map(|d| Some(d.to_string()));
        assert_eq!(distances, expected);
    }
}
