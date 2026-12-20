//! Day 14: Reindeer Olympics
//!
//! Each reindeer repeats a fly-then-rest cycle, so its distance at any time
//! follows directly from the number of whole cycles plus the partial one.
//! Part 2 compares those distances after every second to award the points.

const RACE_SECONDS: u64 = 2503;

pub fn part1(input: &str) -> Option<String> {
    winning_distance(&parse(input)?, RACE_SECONDS).map(|distance| distance.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    winning_points(&parse(input)?, RACE_SECONDS).map(|points| points.to_string())
}

struct Reindeer {
    speed: u64,
    fly_seconds: u64,
    rest_seconds: u64,
}

impl Reindeer {
    fn distance_after(&self, seconds: u64) -> u64 {
        let cycle = self.fly_seconds + self.rest_seconds;
        let flying = seconds / cycle * self.fly_seconds + (seconds % cycle).min(self.fly_seconds);
        flying * self.speed
    }
}

fn parse(input: &str) -> Option<Vec<Reindeer>> {
    input.lines().map(parse_reindeer).collect()
}

/// The numbers in a line are always speed, flying time and resting time.
fn parse_reindeer(line: &str) -> Option<Reindeer> {
    let mut numbers = line
        .split_whitespace()
        .filter_map(|word| word.parse::<u64>().ok());
    let reindeer = Reindeer {
        speed: numbers.next()?,
        fly_seconds: numbers.next()?,
        rest_seconds: numbers.next()?,
    };
    // A zero-length cycle would make the distance undefined.
    (reindeer.fly_seconds > 0).then_some(reindeer)
}

fn winning_distance(herd: &[Reindeer], seconds: u64) -> Option<u64> {
    herd.iter().map(|r| r.distance_after(seconds)).max()
}

/// Every reindeer tied for the lead at the end of a second earns a point.
fn winning_points(herd: &[Reindeer], seconds: u64) -> Option<u64> {
    let mut points = vec![0; herd.len()];
    for second in 1..=seconds {
        let lead = winning_distance(herd, second)?;
        for (score, reindeer) in points.iter_mut().zip(herd) {
            if reindeer.distance_after(second) == lead {
                *score += 1;
            }
        }
    }
    points.into_iter().max()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("14-test.txt") else {
            return;
        };
        let herd = parse(&input).unwrap();
        assert_eq!(winning_distance(&herd, 1000), Some(1120));
    }

    #[test]
    fn part2_example() {
        let Some(input) = crate::example("14-test.txt") else {
            return;
        };
        let herd = parse(&input).unwrap();
        assert_eq!(winning_points(&herd, 1000), Some(689));
    }
}
