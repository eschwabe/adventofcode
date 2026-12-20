//! Day 24: It Hangs in the Balance
//!
//! Only the first group matters, so try group sizes from one package upwards and
//! check the candidates of each size in order of quantum entanglement. The first
//! one whose leftover packages can also be split evenly is the answer.

pub fn part1(input: &str) -> Option<String> {
    Some(best_entanglement(parse(input)?, 3)?.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    Some(best_entanglement(parse(input)?, 4)?.to_string())
}

fn parse(input: &str) -> Option<Vec<u64>> {
    input.lines().map(|line| line.trim().parse().ok()).collect()
}

/// The quantum entanglement of the ideal first group when the packages are split
/// into `groups` groups of equal weight, or `None` if they can't be.
fn best_entanglement(mut weights: Vec<u64>, groups: usize) -> Option<u128> {
    let total: u64 = weights.iter().sum();
    let group_count = u64::try_from(groups).ok()?;
    if !total.is_multiple_of(group_count) {
        return None;
    }
    let target = total / group_count;
    // Heaviest first lets both searches give up on dead ends early.
    weights.sort_unstable_by(|a, b| b.cmp(a));

    // The smallest group never has more than an equal share of the packages.
    (1..=weights.len() / groups).find_map(|size| {
        let mut candidates = Vec::new();
        find_groups(&weights, 0, size, target, &mut Vec::new(), &mut candidates);
        candidates.sort_by_cached_key(|group| entanglement(&weights, group));
        candidates
            .iter()
            .find(|group| can_fill(&without(&weights, group), &mut vec![target; groups - 1]))
            .map(|group| entanglement(&weights, group))
    })
}

/// Collect every way to add `size` packages from `start` onwards to `chosen` that
/// weigh exactly `target`. Groups are lists of indexes into `weights`, which must
/// be sorted heaviest first.
fn find_groups(
    weights: &[u64],
    start: usize,
    size: usize,
    target: u64,
    chosen: &mut Vec<usize>,
    found: &mut Vec<Vec<usize>>,
) {
    if size == 0 {
        if target == 0 {
            found.push(chosen.clone());
        }
        return;
    }
    for (index, &weight) in weights.iter().enumerate().skip(start) {
        // Every later package is at most this heavy, so the target is out of reach.
        if weight * (size as u64) < target {
            break;
        }
        if weight <= target {
            chosen.push(index);
            find_groups(weights, index + 1, size - 1, target - weight, chosen, found);
            chosen.pop();
        }
    }
}

/// The product of the group's weights. `u128` leaves ample room: the real groups
/// hold only a handful of packages weighing a few hundred at most.
fn entanglement(weights: &[u64], group: &[usize]) -> u128 {
    group
        .iter()
        .map(|&index| u128::from(weights[index]))
        .product()
}

fn without(weights: &[u64], group: &[usize]) -> Vec<u64> {
    let rest = weights.iter().enumerate();
    rest.filter(|(index, _)| !group.contains(index))
        .map(|(_, &weight)| weight)
        .collect()
}

/// Whether every package can be placed so that no group exceeds its `room`. When
/// the packages weigh as much as all the room together, that fills each group exactly.
fn can_fill(weights: &[u64], room: &mut [u64]) -> bool {
    let Some((&weight, rest)) = weights.split_first() else {
        return true;
    };
    (0..room.len()).any(|group| {
        // A group with the same room as an earlier one would only repeat its result.
        if room[group] < weight || room[..group].contains(&room[group]) {
            return false;
        }
        room[group] -= weight;
        let filled = can_fill(rest, room);
        room[group] += weight;
        filled
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("24-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("99"));
    }

    #[test]
    fn part2_example() {
        let Some(input) = crate::example("24-test.txt") else {
            return;
        };
        assert_eq!(part2(&input).as_deref(), Some("44"));
    }

    #[test]
    fn leftovers_must_split_evenly() {
        // Each group must weigh 6, but the two 5s can't be topped up.
        assert_eq!(best_entanglement(vec![6, 5, 5, 2], 3), None);
        assert!(!can_fill(&[5, 5, 2], &mut [6, 6]));
        assert!(can_fill(&[5, 4, 2, 1], &mut [6, 6]));
    }

    #[test]
    fn uneven_total_has_no_answer() {
        assert_eq!(best_entanglement(vec![1, 2, 4], 3), None);
    }
}
