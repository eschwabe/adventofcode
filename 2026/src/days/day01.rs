//! Day 1: Dusty Shed
//!
//! Count how often each ID appears, then rank the IDs by that count.

use std::cmp::Reverse;
use std::collections::HashMap;

pub fn part1(input: &str) -> Option<String> {
    let ranked = ids_by_frequency(&parse(input)?);
    let most_common = ranked.first_chunk::<3>()?;
    Some(most_common.iter().product::<u64>().to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let ranked = ids_by_frequency(&parse(input)?);
    let least_common = ranked.last_chunk::<3>()?;
    Some(least_common.iter().product::<u64>().to_string())
}

fn parse(input: &str) -> Option<Vec<u64>> {
    input.lines().map(|line| line.trim().parse().ok()).collect()
}

/// Distinct IDs, most common first.
///
/// The puzzle doesn't say how to break ties, so equal counts are ordered by ID
/// only to keep the result deterministic.
fn ids_by_frequency(ids: &[u64]) -> Vec<u64> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for &id in ids {
        *counts.entry(id).or_default() += 1;
    }

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|&(id, count)| (Reverse(count), id));
    ranked.into_iter().map(|(id, _)| id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("1-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("186276"));
    }

    #[test]
    fn part2_example() {
        let Some(input) = crate::example("1-test.txt") else {
            return;
        };
        assert_eq!(part2(&input).as_deref(), Some("193050"));
    }
}
