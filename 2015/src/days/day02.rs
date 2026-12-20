//! Day 2: I Was Told There Would Be No Math
//!
//! With each box's dimensions sorted, the two smallest span its smallest side.

pub fn part1(input: &str) -> Option<String> {
    let boxes = parse(input)?;
    Some(boxes.iter().map(wrapping_paper).sum::<u64>().to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let boxes = parse(input)?;
    Some(boxes.iter().map(ribbon).sum::<u64>().to_string())
}

/// Dimensions of a box, smallest first.
type Dimensions = [u64; 3];

fn parse(input: &str) -> Option<Vec<Dimensions>> {
    input.lines().map(parse_box).collect()
}

fn parse_box(line: &str) -> Option<Dimensions> {
    let sides: Option<Vec<u64>> = line.trim().split('x').map(|n| n.parse().ok()).collect();
    let mut dimensions: Dimensions = sides?.try_into().ok()?;
    dimensions.sort_unstable();
    Some(dimensions)
}

/// Surface area plus the area of the smallest side.
fn wrapping_paper(&[a, b, c]: &Dimensions) -> u64 {
    2 * (a * b + b * c + c * a) + a * b
}

/// Perimeter of the smallest side plus the volume for the bow.
fn ribbon(&[a, b, c]: &Dimensions) -> u64 {
    2 * (a + b) + a * b * c
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Check each "box expected" line of an example file.
    fn check_examples(name: &str, solve: fn(&str) -> Option<String>) {
        let Some(examples) = crate::example(name) else {
            return;
        };
        for line in examples.lines() {
            let (input, expected) = line.split_once(' ').expect("box and expected answer");
            assert_eq!(solve(input).as_deref(), Some(expected), "box {input}");
        }
    }

    #[test]
    fn part1_examples() {
        check_examples("2-test.txt", part1);
    }

    #[test]
    fn part2_examples() {
        check_examples("2-2-test.txt", part2);
    }
}
