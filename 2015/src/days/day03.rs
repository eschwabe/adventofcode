//! Day 3: Perfectly Spherical Houses in a Vacuum
//!
//! Walk the moves and collect every position in a set; its size is the answer.
//! Two walkers taking turns are two independent walks over alternate moves.

use std::collections::HashSet;

type Position = (i32, i32);

pub fn part1(input: &str) -> Option<String> {
    let moves = parse(input)?;
    let houses: HashSet<Position> = visited(moves.iter()).collect();
    Some(houses.len().to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let moves = parse(input)?;
    let santa = visited(moves.iter().step_by(2));
    let robo_santa = visited(moves.iter().skip(1).step_by(2));
    let houses: HashSet<Position> = santa.chain(robo_santa).collect();
    Some(houses.len().to_string())
}

/// Each move as an (east, north) step.
fn parse(input: &str) -> Option<Vec<Position>> {
    input
        .trim()
        .chars()
        .map(|c| match c {
            '^' => Some((0, 1)),
            'v' => Some((0, -1)),
            '>' => Some((1, 0)),
            '<' => Some((-1, 0)),
            _ => None,
        })
        .collect()
}

/// Every position on the route, including the start.
fn visited<'a>(moves: impl Iterator<Item = &'a Position>) -> impl Iterator<Item = Position> {
    let start = (0, 0);
    let stops = moves.scan(start, |(x, y), (dx, dy)| {
        *x += dx;
        *y += dy;
        Some((*x, *y))
    });
    std::iter::once(start).chain(stops)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Check a solver against a file with one "moves expected" pair per line.
    fn check(solve: fn(&str) -> Option<String>, file: &str) {
        let Some(examples) = crate::example(file) else {
            return;
        };
        for line in examples.lines() {
            let (moves, expected) = line.split_once(' ').expect("moves and expected count");
            assert_eq!(solve(moves).as_deref(), Some(expected), "{moves}");
        }
    }

    #[test]
    fn part1_examples() {
        check(part1, "3-test.txt");
    }

    #[test]
    fn part2_examples() {
        check(part2, "3-2-test.txt");
    }
}
