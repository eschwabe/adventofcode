//! Day 8: Matchsticks
//!
//! The strings never need building: each escape sequence shrinks by a fixed
//! number of characters, so it is enough to add up the differences.

pub fn part1(input: &str) -> Option<String> {
    total(input, decoding_savings)
}

pub fn part2(_input: &str) -> Option<String> {
    None
}

/// Sums `difference` over the contents of every literal in the list.
fn total(input: &str, difference: impl Fn(&str) -> Option<usize>) -> Option<String> {
    let sum: usize = input
        .lines()
        .map(|line| difference(unquote(line.trim())?))
        .sum::<Option<usize>>()?;
    Some(sum.to_string())
}

/// The text between a literal's surrounding quotes, escapes left as written.
fn unquote(literal: &str) -> Option<&str> {
    literal.strip_prefix('"')?.strip_suffix('"')
}

/// How many characters shorter the in-memory string is than its literal.
///
/// Returns `None` if the contents hold an unknown or incomplete escape, or a
/// quote that isn't escaped.
fn decoding_savings(contents: &str) -> Option<usize> {
    let mut savings = 2; // the surrounding quotes
    let mut chars = contents.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next()? {
                '\\' | '"' => savings += 1,
                'x' => {
                    for _ in 0..2 {
                        chars.next().filter(char::is_ascii_hexdigit)?;
                    }
                    savings += 3;
                }
                _ => return None,
            },
            '"' => return None,
            _ => {}
        }
    }
    Some(savings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("8-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("12"));
    }

    #[test]
    fn malformed_literals_are_rejected() {
        for literal in [
            r#"""#, r#"abc"#, r#""\""#, r#""\q""#, r#""\x4""#, r#""a"b""#,
        ] {
            assert_eq!(part1(literal), None, "{literal}");
        }
    }
}
