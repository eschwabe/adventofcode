//! Day 17: No Such Thing as Too Much
//!
//! Count subsets with a given sum by adding one container at a time and tracking
//! how many ways each volume can be reached, rather than listing every subset.

const EGGNOG: usize = 150;

pub fn part1(input: &str) -> Option<String> {
    Some(combinations(&parse(input)?, EGGNOG).to_string())
}

pub fn part2(_input: &str) -> Option<String> {
    None
}

fn parse(input: &str) -> Option<Vec<usize>> {
    input.lines().map(|line| line.trim().parse().ok()).collect()
}

/// How many sets of containers hold exactly `target` liters.
fn combinations(containers: &[usize], target: usize) -> u64 {
    // ways[volume] is the number of sets, of the containers seen so far, with that volume.
    let mut ways = vec![0; target + 1];
    ways[0] = 1;
    for &capacity in containers {
        // Largest volume first, so that each container is used at most once.
        for volume in (capacity..=target).rev() {
            ways[volume] += ways[volume - capacity];
        }
    }
    ways[target]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example stores less eggnog than the real puzzle.
    const EXAMPLE_EGGNOG: usize = 25;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("17-test.txt") else {
            return;
        };
        let containers = parse(&input).expect("valid example");
        assert_eq!(combinations(&containers, EXAMPLE_EGGNOG), 4);
    }
}
