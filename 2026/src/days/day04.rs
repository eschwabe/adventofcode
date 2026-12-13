//! Day 4: Perilous Pier
//!
//! A repeating instruction list of length `p` can print a barcode exactly when the
//! known colors at positions sharing the same index modulo `p` all agree.

const UNKNOWN: u8 = b'?';

pub fn part1(input: &str) -> Option<String> {
    let total: usize = input.lines().map(min_instructions).sum();
    Some(total.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let barcode: String = input.lines().collect();
    Some(min_instructions(&barcode).to_string())
}

/// Fewest instructions that reproduce every known color in the barcode.
fn min_instructions(barcode: &str) -> usize {
    let colors = barcode.as_bytes();
    (1..colors.len())
        .find(|&period| repeats_with_period(colors, period))
        .unwrap_or(colors.len())
}

/// Whether repeating some list of `period` colors can match every known color.
fn repeats_with_period(colors: &[u8], period: usize) -> bool {
    (0..period).all(|offset| {
        let mut known = colors
            .iter()
            .skip(offset)
            .step_by(period)
            .filter(|&&color| color != UNKNOWN);
        known
            .next()
            .is_none_or(|first| known.all(|color| color == first))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("4-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("16"));
    }

    #[test]
    fn min_instructions_per_barcode() {
        let Some(input) = crate::example("4-test.txt") else {
            return;
        };
        let costs: Vec<usize> = input.lines().map(min_instructions).collect();
        assert_eq!(costs, [3, 2, 5, 4, 1, 1]);
    }

    #[test]
    fn part2_example() {
        let Some(input) = crate::example("4-2-test.txt") else {
            return;
        };
        assert_eq!(part2(&input).as_deref(), Some("16"));
    }

    #[test]
    fn part2_example_already_joined() {
        let Some(input) = crate::example("4-3-test.txt") else {
            return;
        };
        assert_eq!(part2(&input).as_deref(), Some("16"));
    }
}
