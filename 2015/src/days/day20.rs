//! Day 20: Infinite Elves and Infinite Houses
//!
//! Rather than factor each house number, walk each elf down the street like a sieve,
//! adding up deliveries. Houses up to N are only visited by elves up to N, so a street
//! of N houses has exact totals; double its length until some house has enough.

pub fn part1(input: &str) -> Option<String> {
    let target = parse(input)?;
    Some(lowest_house(target, 10, usize::MAX).to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let target = parse(input)?;
    Some(lowest_house(target, 11, 50).to_string())
}

fn parse(input: &str) -> Option<u64> {
    input.trim().parse().ok()
}

/// The first house to get at least `target` presents.
///
/// Always found, because house N gets at least N presents from elf N.
fn lowest_house(target: u64, presents_per_number: u64, houses_per_elf: usize) -> usize {
    let mut street_length = 1;
    loop {
        let presents = deliver(street_length, presents_per_number, houses_per_elf);
        if let Some(index) = presents.iter().position(|&total| total >= target) {
            return index + 1;
        }
        street_length *= 2;
    }
}

/// Presents received by each of the first `street_length` houses; house 1 is at index 0.
fn deliver(street_length: usize, presents_per_number: u64, houses_per_elf: usize) -> Vec<u64> {
    let mut presents = vec![0; street_length];
    for elf in 1..=street_length {
        let delivery = elf as u64 * presents_per_number;
        for total in presents
            .iter_mut()
            .skip(elf - 1)
            .step_by(elf)
            .take(houses_per_elf)
        {
            *total += delivery;
        }
    }
    presents
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each line of the example file is an input and its expected answer.
    #[test]
    fn part1_examples() {
        let Some(examples) = crate::example("20-test.txt") else {
            return;
        };
        for line in examples.lines() {
            let (input, expected) = line.split_once(' ').expect("input and expected answer");
            assert_eq!(part1(input).as_deref(), Some(expected), "input {input}");
        }
    }

    #[test]
    fn elves_stop_after_their_last_house() {
        let presents = deliver(51, 11, 50);
        assert_eq!(presents[49], 11 * (1 + 2 + 5 + 10 + 25 + 50));
        // House 51 would be elf 1's 51st.
        assert_eq!(presents[50], 11 * (3 + 17 + 51));
    }
}
