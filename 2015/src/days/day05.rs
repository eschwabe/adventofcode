//! Day 5: Doesn't He Have Intern-Elves For This?
//!
//! Every rule looks at a few neighbouring letters, so sliding windows over the
//! bytes of each string are enough.

pub fn part1(input: &str) -> Option<String> {
    count_nice(input, is_nice)
}

pub fn part2(input: &str) -> Option<String> {
    count_nice(input, is_nicer)
}

fn count_nice(input: &str, rule: fn(&[u8]) -> bool) -> Option<String> {
    let strings = parse(input)?;
    Some(strings.into_iter().filter(|s| rule(s)).count().to_string())
}

/// One string per line; `None` if any isn't made of lowercase ASCII letters.
fn parse(input: &str) -> Option<Vec<&[u8]>> {
    input
        .lines()
        .map(|line| {
            let string = line.trim().as_bytes();
            let valid = !string.is_empty() && string.iter().all(u8::is_ascii_lowercase);
            valid.then_some(string)
        })
        .collect()
}

/// Part 1: three vowels, a doubled letter and no forbidden pair.
fn is_nice(string: &[u8]) -> bool {
    let vowels = string.iter().filter(|c| b"aeiou".contains(c)).count();
    let has_double = string.windows(2).any(|pair| pair[0] == pair[1]);
    let has_forbidden = string
        .windows(2)
        .any(|pair| matches!(pair, b"ab" | b"cd" | b"pq" | b"xy"));
    vowels >= 3 && has_double && !has_forbidden
}

/// Part 2: a pair that appears again without overlapping, and a letter that
/// repeats with exactly one letter between.
fn is_nicer(string: &[u8]) -> bool {
    let has_repeated_pair = string.windows(2).enumerate().any(|(i, pair)| {
        // Searching from just past the pair rules out overlaps.
        string[i + 2..].windows(2).any(|later| later == pair)
    });
    let has_sandwich = string.windows(3).any(|triple| triple[0] == triple[2]);
    has_repeated_pair && has_sandwich
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each example line holds a string and its verdict, "nice" or "naughty".
    fn check_examples(name: &str, part: fn(&str) -> Option<String>) {
        let Some(examples) = crate::example(name) else {
            return;
        };
        for line in examples.lines() {
            let (string, verdict) = line.split_once(' ').expect("string and verdict");
            let expected = match verdict {
                "nice" => "1",
                "naughty" => "0",
                other => panic!("unknown verdict {other}"),
            };
            assert_eq!(part(string).as_deref(), Some(expected), "{string}");
        }
    }

    #[test]
    fn part1_examples() {
        check_examples("5-test.txt", part1);
    }

    #[test]
    fn part2_examples() {
        check_examples("5-2-test.txt", part2);
    }
}
