//! Day 8: Word Pass
//!
//! Each step N appends N letters, so the string grows quadratically and only
//! about sqrt(2 * end) steps are needed. Simulating them directly is enough.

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

/// Append the `step` letters starting at the `step`th letter, reversed.
/// `None` if the string is too short, which only happens for seeds under 2 letters.
fn extend(text: &mut Vec<u8>, step: usize) -> Option<()> {
    let first = step - 1;
    let mut copied = text.get(first..first + step)?.to_vec();
    copied.reverse();
    text.append(&mut copied);
    Some(())
}

pub fn part1(input: &str) -> Option<String> {
    let Puzzle {
        seed,
        start,
        length,
    } = parse(input)?;
    let first = start.checked_sub(1)?;
    let end = first + length;

    let mut text = seed.into_bytes();
    let mut step = 1;
    while text.len() < end {
        extend(&mut text, step)?;
        step += 1;
    }
    String::from_utf8(text[first..end].to_vec()).ok()
}

pub fn part2(_input: &str) -> Option<String> {
    None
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

    /// Each block of the walkthrough ends with the string after that step.
    #[test]
    fn extend_matches_every_example_step() {
        let Some(input) = crate::example("8-test.txt") else {
            return;
        };
        let Some(walkthrough) = crate::example("8-2-test.txt") else {
            return;
        };
        let mut text = parse(&input).unwrap().seed.into_bytes();
        let mut steps = 0;
        for block in walkthrough.trim_end().split("\n\n") {
            steps += 1;
            extend(&mut text, steps).unwrap();
            let expected = block.lines().last().unwrap();
            assert_eq!(str::from_utf8(&text), Ok(expected), "step {steps}");
        }
        assert_eq!(steps, 11);
    }
}
