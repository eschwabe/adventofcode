//! Day 17: No Such Thing as Too Much
//!
//! Count subsets with a given sum by adding one container at a time and tracking
//! how many ways each volume can be reached, rather than listing every subset.
//! Keeping a separate tally per number of containers answers both parts.

const EGGNOG: usize = 150;

pub fn part1(input: &str) -> Option<String> {
    let combinations = combinations_by_size(&parse(input)?, EGGNOG);
    Some(all_sizes(&combinations).to_string())
}

/// `None` if no combination fits exactly.
pub fn part2(input: &str) -> Option<String> {
    let combinations = combinations_by_size(&parse(input)?, EGGNOG);
    Some(smallest_size(&combinations)?.to_string())
}

fn parse(input: &str) -> Option<Vec<usize>> {
    input.lines().map(|line| line.trim().parse().ok()).collect()
}

fn all_sizes(combinations: &[u64]) -> u64 {
    combinations.iter().sum()
}

/// The number of combinations that use as few containers as possible.
fn smallest_size(combinations: &[u64]) -> Option<u64> {
    combinations.iter().copied().find(|&count| count > 0)
}

/// How many sets of containers hold exactly `target` liters, indexed by the
/// number of containers in the set.
fn combinations_by_size(containers: &[usize], target: usize) -> Vec<u64> {
    // ways[size][volume] counts the sets, of the containers seen so far, with
    // that many containers and that total volume.
    let mut ways = vec![vec![0; target + 1]; containers.len() + 1];
    ways[0][0] = 1;
    for &capacity in containers {
        // Largest size first, so that each container is used at most once.
        for size in (1..ways.len()).rev() {
            for volume in capacity..=target {
                ways[size][volume] += ways[size - 1][volume - capacity];
            }
        }
    }
    ways.iter().map(|by_volume| by_volume[target]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example stores less eggnog than the real puzzle.
    const EXAMPLE_EGGNOG: usize = 25;

    fn example_combinations() -> Option<Vec<u64>> {
        let input = crate::example("17-test.txt")?;
        let containers = parse(&input).expect("valid example");
        Some(combinations_by_size(&containers, EXAMPLE_EGGNOG))
    }

    #[test]
    fn part1_example() {
        let Some(combinations) = example_combinations() else {
            return;
        };
        assert_eq!(all_sizes(&combinations), 4);
    }

    #[test]
    fn part2_example() {
        let Some(combinations) = example_combinations() else {
            return;
        };
        assert_eq!(smallest_size(&combinations), Some(3));
    }
}
