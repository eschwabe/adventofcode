//! Day 11: Corporate Policy
//!
//! Count upwards from the old password, but never step onto a forbidden letter: bumping it
//! and resetting everything to its right skips all the passwords that share that prefix.

type Password = [u8; 8];

pub fn part1(input: &str) -> Option<String> {
    next_valid(parse(input)?).map(to_text)
}

/// The password after the one from part 1.
pub fn part2(input: &str) -> Option<String> {
    next_valid(parse(input)?).and_then(next_valid).map(to_text)
}

fn parse(input: &str) -> Option<Password> {
    let password: Password = input.trim_end().as_bytes().try_into().ok()?;
    password
        .iter()
        .all(u8::is_ascii_lowercase)
        .then_some(password)
}

fn to_text(password: Password) -> String {
    password.into_iter().map(char::from).collect()
}

/// The first valid password after this one, or `None` if there are none left.
fn next_valid(password: Password) -> Option<Password> {
    std::iter::successors(increment(password), |&p| increment(p)).find(is_valid)
}

/// The next password without forbidden letters, or `None` after the last one.
fn increment(mut password: Password) -> Option<Password> {
    // Only the starting password can already contain a forbidden letter.
    let index = password
        .iter()
        .position(|&c| is_forbidden(c))
        .or_else(|| password.iter().rposition(|&c| c != b'z'))?;

    password[index] += 1;
    if is_forbidden(password[index]) {
        // No two forbidden letters are adjacent, so one more step is enough.
        password[index] += 1;
    }
    password[index + 1..].fill(b'a');
    Some(password)
}

fn is_forbidden(letter: u8) -> bool {
    matches!(letter, b'i' | b'l' | b'o')
}

fn is_valid(password: &Password) -> bool {
    !password.iter().any(|&c| is_forbidden(c)) && has_straight(password) && has_two_pairs(password)
}

fn has_straight(password: &Password) -> bool {
    password
        .windows(3)
        .any(|w| w[0] + 1 == w[1] && w[1] + 1 == w[2])
}

/// Whether two different letters are doubled. Pairs of different letters can't overlap.
fn has_two_pairs(password: &Password) -> bool {
    let mut pairs = password.windows(2).filter(|w| w[0] == w[1]).map(|w| w[0]);
    pairs
        .next()
        .is_some_and(|first| pairs.any(|other| other != first))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each line of the example file is an old password and the next valid one.
    #[test]
    fn part1_examples() {
        let Some(examples) = crate::example("11-test.txt") else {
            return;
        };
        for line in examples.lines() {
            let (input, expected) = line.split_once(' ').expect("old and new password");
            assert_eq!(part1(input).as_deref(), Some(expected), "input {input}");
        }
    }

    /// Each line of the example file is a password that breaks at least one rule.
    #[test]
    fn invalid_examples() {
        let Some(examples) = crate::example("11-2-test.txt") else {
            return;
        };
        for line in examples.lines() {
            let password = parse(line).expect("eight lowercase letters");
            assert!(!is_valid(&password), "password {line}");
        }
    }
}
