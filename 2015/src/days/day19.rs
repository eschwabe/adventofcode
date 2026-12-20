//! Day 19: Medicine for Rudolph
//!
//! Apply each replacement at every place it matches and count the distinct
//! results.

use std::collections::HashSet;

pub fn part1(input: &str) -> Option<String> {
    let (replacements, medicine) = parse(input)?;
    Some(
        one_step_molecules(&replacements, medicine)
            .len()
            .to_string(),
    )
}

pub fn part2(_input: &str) -> Option<String> {
    None
}

/// Splits the input into its `(from, to)` replacements and the medicine molecule.
fn parse(input: &str) -> Option<(Vec<(&str, &str)>, &str)> {
    let mut lines = input.lines().map(str::trim).filter(|line| !line.is_empty());
    let medicine = lines.next_back()?;
    let replacements = lines
        .map(|line| line.split_once(" => "))
        .collect::<Option<_>>()?;
    Some((replacements, medicine))
}

/// Every distinct molecule that a single replacement can turn `molecule` into.
fn one_step_molecules(replacements: &[(&str, &str)], molecule: &str) -> HashSet<String> {
    replacements
        .iter()
        .flat_map(|&(from, to)| {
            molecule.match_indices(from).map(move |(at, _)| {
                let (before, after) = (&molecule[..at], &molecule[at + from.len()..]);
                format!("{before}{to}{after}")
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        for (file, expected) in [("19-test.txt", "4"), ("19-2-test.txt", "7")] {
            let Some(input) = crate::example(file) else {
                return;
            };
            assert_eq!(part1(&input).as_deref(), Some(expected), "{file}");
        }
    }
}
