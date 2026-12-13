//! Day 10: Icy Expanse
//!
//! Robots are interchangeable, so they never get in each other's way: if one would
//! have to pass through another, the two can swap shelters for the same total. Each
//! region is then a minimum-cost matching of robots to shelters by walking distance.

use std::collections::{HashSet, VecDeque};

type Position = (usize, usize);

struct Region {
    /// Every tile that isn't a crystal.
    open: HashSet<Position>,
    robots: Vec<Position>,
    shelters: Vec<Position>,
}

pub fn part1(input: &str) -> Option<String> {
    let product: u64 = parse(input)
        .iter()
        .map(fewest_instructions)
        .product::<Option<u64>>()?;
    Some(product.to_string())
}

pub fn part2(_input: &str) -> Option<String> {
    None
}

fn parse(input: &str) -> Vec<Region> {
    input.trim().split("\n\n").map(parse_region).collect()
}

fn parse_region(block: &str) -> Region {
    let mut region = Region {
        open: HashSet::new(),
        robots: Vec::new(),
        shelters: Vec::new(),
    };
    for (row, line) in block.lines().enumerate() {
        for (col, tile) in line.bytes().enumerate() {
            let position = (row, col);
            match tile {
                b'@' => region.robots.push(position),
                b'S' => region.shelters.push(position),
                b'.' => {}
                _ => continue,
            }
            region.open.insert(position);
        }
    }
    region
}

/// Cheapest way to give every robot its own shelter, or `None` if that's impossible.
///
/// Robots are placed in order, tracking the set of shelters taken so far as a bitmask.
/// This is exponential in the number of shelters, which is at most 12 in the real input.
fn fewest_instructions(region: &Region) -> Option<u64> {
    let mut cheapest: Vec<Option<u64>> = vec![None; 1 << region.shelters.len()];
    cheapest[0] = Some(0);

    for distances in shelter_distances(region) {
        let mut next = vec![None; cheapest.len()];
        for (taken, cost) in cheapest.iter().enumerate() {
            let Some(cost) = cost else { continue };
            for (shelter, distance) in distances.iter().enumerate() {
                let Some(distance) = distance else { continue };
                let bit = 1 << shelter;
                if taken & bit == 0 {
                    let total = cost + distance;
                    let best = next[taken | bit].get_or_insert(total);
                    *best = total.min(*best);
                }
            }
        }
        cheapest = next;
    }
    cheapest.into_iter().flatten().min()
}

/// For each robot, its walking distance to each shelter (`None` if unreachable).
fn shelter_distances(region: &Region) -> Vec<Vec<Option<u64>>> {
    let mut distances = vec![vec![None; region.shelters.len()]; region.robots.len()];
    for (row, &robot) in distances.iter_mut().zip(&region.robots) {
        let mut seen = HashSet::from([robot]);
        let mut queue = VecDeque::from([(robot, 0)]);
        while let Some((position, steps)) = queue.pop_front() {
            if let Some(shelter) = region.shelters.iter().position(|&s| s == position) {
                row[shelter] = Some(steps);
            }
            for neighbor in neighbors(position) {
                if region.open.contains(&neighbor) && seen.insert(neighbor) {
                    queue.push_back((neighbor, steps + 1));
                }
            }
        }
    }
    distances
}

fn neighbors((row, col): Position) -> impl Iterator<Item = Position> {
    [(-1, 0), (1, 0), (0, -1), (0, 1)]
        .into_iter()
        .filter_map(move |(down, right)| {
            Some((
                row.checked_add_signed(down)?,
                col.checked_add_signed(right)?,
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("10-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("48384"));
    }

    #[test]
    fn fewest_instructions_per_region() {
        let Some(input) = crate::example("10-test.txt") else {
            return;
        };
        let fewest: Vec<_> = parse(&input).iter().map(fewest_instructions).collect();
        assert_eq!(fewest, [Some(28), Some(36), Some(48)]);
    }

    #[test]
    fn robot_to_shelter_distances() {
        let Some(input) = crate::example("10-2-test.txt") else {
            return;
        };
        let regions = parse(&input);
        let [region] = regions.as_slice() else {
            panic!("expected one region, got {}", regions.len());
        };
        let distances = shelter_distances(region);
        let own_shelter: Vec<_> = (0..3).map(|i| distances[i][i]).collect();
        assert_eq!(own_shelter, [Some(8), Some(8), Some(12)]);
        assert_eq!(fewest_instructions(region), Some(28));
    }
}
