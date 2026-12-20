//! Day 25: Let It Snow
//!
//! The nth code is the first code times a constant to the power n - 1, so once the
//! grid position is turned into n, modular exponentiation gives the code directly.

const FIRST_CODE: u64 = 20_151_125;
const MULTIPLIER: u64 = 252_533;
const MODULUS: u64 = 33_554_393;

pub fn part1(input: &str) -> Option<String> {
    let (row, column) = parse(input)?;
    Some(code_at(row, column).to_string())
}

/// The 1-based row and column, which are the only two numbers in the message.
fn parse(input: &str) -> Option<(u64, u64)> {
    let mut numbers = input
        .split(|c: char| !c.is_ascii_digit())
        .filter(|digits| !digits.is_empty())
        .map(|digits| digits.parse::<u32>().ok().filter(|&n| n > 0));
    let row = numbers.next()??;
    let column = numbers.next()??;
    numbers
        .next()
        .is_none()
        .then_some((row.into(), column.into()))
}

fn code_at(row: u64, column: u64) -> u64 {
    FIRST_CODE * pow_mod(MULTIPLIER, codes_before(row, column), MODULUS) % MODULUS
}

/// How many codes are written before the one at this position.
///
/// Diagonal d holds d codes, so the diagonals before it hold 1 + 2 + ... + (d - 1).
fn codes_before(row: u64, column: u64) -> u64 {
    let diagonal = row + column - 1;
    diagonal * (diagonal - 1) / 2 + (column - 1)
}

/// Exponentiation by squaring. `modulus` must fit in 32 bits so products can't overflow.
fn pow_mod(mut base: u64, mut exponent: u64, modulus: u64) -> u64 {
    let mut result = 1;
    while exponent > 0 {
        if exponent % 2 == 1 {
            result = result * base % modulus;
        }
        base = base * base % modulus;
        exponent /= 2;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example file is the top-left corner of the grid of codes.
    #[test]
    fn part1_example() {
        let Some(grid) = crate::example("25-test.txt") else {
            return;
        };
        for (row, line) in (1..).zip(grid.lines()) {
            for (column, expected) in (1..).zip(line.split_whitespace()) {
                let message = format!("row {row}, column {column}.\n");
                assert_eq!(part1(&message).as_deref(), Some(expected), "{message}");
            }
        }
    }

    #[test]
    fn rejects_bad_input() {
        for message in ["", "row 1", "row 0, column 1", "1 2 3"] {
            assert_eq!(part1(message), None, "{message:?}");
        }
    }
}
