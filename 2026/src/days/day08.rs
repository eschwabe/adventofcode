//! Day 8: Word Pass
//!
//! The string is far too long to build in part 2, but every appended letter is
//! a copy of one at a known earlier position. Following those copies back
//! reaches the seed in a few hops, since each one takes a position p to at most
//! about 2 * sqrt(2p).

/// Added to the password start in part 2.
const START_OFFSET: usize = 100_000_000_000_000;

struct Puzzle {
    seed: String,
    /// 1-based position of the password's first letter.
    start: usize,
    length: usize,
}

fn parse(input: &str) -> Option<Puzzle> {
    let field = |name: &str| {
        input
            .lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))
            .map(str::trim)
    };
    Some(Puzzle {
        seed: field("Seed")?.to_string(),
        start: field("Password start")?.parse().ok()?,
        length: field("Password length")?.parse().ok()?,
    })
}

/// The 0-based position that the letter at `appended` was copied from, where
/// `appended` counts from the end of the seed.
///
/// Step n appends n letters after the n(n-1)/2 from earlier steps, copying
/// positions n-1..=2n-2 in reverse.
fn copied_from(appended: usize) -> usize {
    // The largest n with n(n-1)/2 <= appended.
    let step = (8 * appended + 1).isqrt().div_ceil(2);
    let offset = appended - step * (step - 1) / 2;
    2 * step - 2 - offset
}

/// The letter at a 0-based position of the fully extended string.
/// The seed must have at least 2 letters so that every copy leads backwards.
fn letter_at(seed: &[char], mut position: usize) -> char {
    while position >= seed.len() {
        position = copied_from(position - seed.len());
    }
    seed[position]
}

/// `None` if the input is malformed or the seed is under 2 letters, which is
/// too short for step 2.
fn password(input: &str, start_offset: usize) -> Option<String> {
    let puzzle = parse(input)?;
    let seed: Vec<char> = puzzle.seed.chars().collect();
    if seed.len() < 2 {
        return None;
    }
    let first = (puzzle.start + start_offset).checked_sub(1)?;
    Some(
        (first..first + puzzle.length)
            .map(|position| letter_at(&seed, position))
            .collect(),
    )
}

pub fn part1(input: &str) -> Option<String> {
    password(input, 0)
}

pub fn part2(input: &str) -> Option<String> {
    password(input, START_OFFSET)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("8-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("dceacbed"));
    }

    #[test]
    fn part2_example() {
        let Some(input) = crate::example("8-test.txt") else {
            return;
        };
        assert_eq!(part2(&input).as_deref(), Some("edebcaac"));
    }

    /// Each block of the walkthrough ends with the string after that step.
    #[test]
    fn letters_match_every_example_step() {
        let Some(input) = crate::example("8-test.txt") else {
            return;
        };
        let Some(walkthrough) = crate::example("8-2-test.txt") else {
            return;
        };
        let seed: Vec<char> = parse(&input).unwrap().seed.chars().collect();
        let blocks: Vec<&str> = walkthrough.trim_end().split("\n\n").collect();
        assert_eq!(blocks.len(), 11);
        for block in blocks {
            let expected = block.lines().last().unwrap();
            let actual: String = (0..expected.len())
                .map(|position| letter_at(&seed, position))
                .collect();
            assert_eq!(actual, expected);
        }
    }
}
