//! Day 10: Elves Look, Elves Say
//!
//! Each round replaces every run of equal digits with its length and the digit.
//! The sequence grows by only about 30% a round, so it can simply be built in full.

pub fn part1(input: &str) -> Option<String> {
    Some(length_after(parse(input)?, 40).to_string())
}

pub fn part2(input: &str) -> Option<String> {
    Some(length_after(parse(input)?, 50).to_string())
}

fn parse(input: &str) -> Option<String> {
    let digits = input.trim_end();
    let valid = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
    valid.then(|| digits.to_string())
}

fn length_after(start: String, rounds: usize) -> usize {
    (0..rounds)
        .fold(start, |sequence, _| look_and_say(&sequence))
        .len()
}

fn look_and_say(sequence: &str) -> String {
    let mut next = String::with_capacity(sequence.len() * 2);
    for run in sequence.as_bytes().chunk_by(|a, b| a == b) {
        next.push_str(&run.len().to_string());
        next.push(char::from(run[0]));
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each line of the example file is a sequence and the one that follows it.
    #[test]
    fn look_and_say_examples() {
        let Some(examples) = crate::example("10-test.txt") else {
            return;
        };
        for line in examples.lines() {
            let (sequence, expected) = line.split_once(' ').expect("sequence and its successor");
            assert_eq!(look_and_say(sequence), expected, "sequence {sequence}");
        }
    }
}
