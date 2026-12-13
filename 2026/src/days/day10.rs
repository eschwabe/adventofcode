//! Day 10: Icy Expanse
//!
//! Robots are interchangeable, so they never get in each other's way: if one would
//! have to pass through another, the two can swap shelters for the same total. Each
//! region is then a minimum-cost matching of robots to shelters by walking distance.
//!
//! When instructions are broadcast, every robot turns out to be walled into a maze of its
//! own, so a region is one search over the robots' joint positions. That space is huge
//! with a dozen robots, so A* is guided by exact solutions for each pair of robots.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

type Position = (usize, usize);

const DIRECTIONS: usize = 4;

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

pub fn part2(input: &str) -> Option<String> {
    let product: u64 = parse(input)
        .iter()
        .map(fewest_broadcasts)
        .product::<Option<u64>>()?;
    Some(product.to_string())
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
    region
        .robots
        .iter()
        .map(|&robot| {
            let reachable: HashMap<Position, u64> = walk(region, robot).into_iter().collect();
            region
                .shelters
                .iter()
                .map(|shelter| reachable.get(shelter).copied())
                .collect()
        })
        .collect()
}

/// Every tile reachable from `start` with its distance, nearest first.
fn walk(region: &Region, start: Position) -> Vec<(Position, u64)> {
    let mut reached = Vec::new();
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((position, steps)) = queue.pop_front() {
        reached.push((position, steps));
        for neighbor in neighbors(position).into_iter().flatten() {
            if region.open.contains(&neighbor) && seen.insert(neighbor) {
                queue.push_back((neighbor, steps + 1));
            }
        }
    }
    reached
}

/// The tiles up, down, left and right of a position, where they exist.
fn neighbors((row, col): Position) -> [Option<Position>; DIRECTIONS] {
    [(-1, 0), (1, 0), (0, -1), (0, 1)].map(|(down, right)| {
        Some((
            row.checked_add_signed(down)?,
            col.checked_add_signed(right)?,
        ))
    })
}

/// The walled-off area around one robot, with tiles numbered from the robot's start at 0.
struct Maze {
    shelter: usize,
    /// Where each tile leads for each direction; a blocked robot stays put.
    moves: Vec<[usize; DIRECTIONS]>,
}

/// Split a region into one maze per robot.
///
/// The puzzle doesn't promise that robots are walled off from each other, but they are in
/// the examples and the real input. Returns `None` if a maze doesn't have exactly one
/// robot and one shelter, because robots could then block each other.
fn mazes(region: &Region) -> Option<Vec<Maze>> {
    region
        .robots
        .iter()
        .map(|&robot| {
            let tiles: Vec<Position> = walk(region, robot).into_iter().map(|(p, _)| p).collect();
            let index: HashMap<Position, usize> =
                tiles.iter().enumerate().map(|(i, &p)| (p, i)).collect();

            let robots = region.robots.iter().filter(|p| index.contains_key(p));
            let mut shelters = region.shelters.iter().filter_map(|p| index.get(p));
            let (1, Some(&shelter), None) = (robots.count(), shelters.next(), shelters.next())
            else {
                return None;
            };

            let moves = tiles
                .iter()
                .enumerate()
                .map(|(here, &tile)| {
                    neighbors(tile).map(|next| {
                        next.and_then(|next| index.get(&next).copied())
                            .unwrap_or(here)
                    })
                })
                .collect();
            Some(Maze { shelter, moves })
        })
        .collect()
}

/// Fewest broadcast instructions that leave every robot in its shelter at once.
///
/// A* over the joint positions. The estimate is the largest number of broadcasts any two
/// robots need when the rest are ignored, which can never be too high.
fn fewest_broadcasts(region: &Region) -> Option<u64> {
    let mazes = mazes(region)?;
    let pairs: Vec<PairDistances> = (0..mazes.len())
        .flat_map(|a| (a..mazes.len()).map(move |b| (a, b)))
        .map(|(a, b)| PairDistances::new(&mazes, a, b))
        .collect();
    let estimate = |positions: &[usize]| -> Option<u64> {
        pairs.iter().try_fold(0, |most, pair| {
            pair.get(positions).map(|distance| most.max(distance))
        })
    };

    // Check that packed states fit in a u64.
    mazes
        .iter()
        .try_fold(1u64, |size, maze| size.checked_mul(maze.moves.len() as u64))?;

    let start = vec![0; mazes.len()];
    let goal: Vec<usize> = mazes.iter().map(|maze| maze.shelter).collect();
    let goal = pack(&mazes, &goal);

    // Among equal totals, the state furthest along comes first.
    let mut queue = BinaryHeap::from([(Reverse(estimate(&start)?), 0, pack(&mazes, &start))]);
    let mut fewest = HashMap::from([(pack(&mazes, &start), 0)]);
    let mut positions = start;
    let mut next = positions.clone();
    while let Some((_, sent, state)) = queue.pop() {
        if state == goal {
            return Some(sent);
        }
        if fewest[&state] < sent {
            continue;
        }
        unpack(&mazes, state, &mut positions);
        for direction in 0..DIRECTIONS {
            for ((next, &tile), maze) in next.iter_mut().zip(&positions).zip(&mazes) {
                *next = maze.moves[tile][direction];
            }
            let sent = sent + 1;
            let state = pack(&mazes, &next);
            if fewest.get(&state).is_some_and(|&best| best <= sent) {
                continue;
            }
            fewest.insert(state, sent);
            if let Some(remaining) = estimate(&next) {
                queue.push((Reverse(sent + remaining), sent, state));
            }
        }
    }
    None
}

/// Encode one tile per maze as a single mixed-radix number.
fn pack(mazes: &[Maze], positions: &[usize]) -> u64 {
    mazes.iter().zip(positions).fold(0, |state, (maze, &tile)| {
        state * maze.moves.len() as u64 + tile as u64
    })
}

fn unpack(mazes: &[Maze], mut state: u64, positions: &mut [usize]) {
    for (maze, tile) in mazes.iter().zip(positions).rev() {
        let size = maze.moves.len() as u64;
        *tile = (state % size) as usize;
        state /= size;
    }
}

/// Broadcasts needed to shelter two robots at once, from every combination of their tiles.
struct PairDistances {
    a: usize,
    b: usize,
    width: usize,
    distances: Vec<Option<u64>>,
}

impl PairDistances {
    /// Search backwards from both robots being in their shelters.
    fn new(mazes: &[Maze], a: usize, b: usize) -> Self {
        let width = mazes[b].moves.len();
        let mut pair = Self {
            a,
            b,
            width,
            distances: vec![None; mazes[a].moves.len() * width],
        };
        let (arrivals_a, arrivals_b) = (arrivals(&mazes[a]), arrivals(&mazes[b]));
        let goal = (mazes[a].shelter, mazes[b].shelter);
        pair.distances[goal.0 * width + goal.1] = Some(0);
        let mut queue = VecDeque::from([(goal, 0)]);
        while let Some(((tile_a, tile_b), steps)) = queue.pop_front() {
            for direction in 0..DIRECTIONS {
                for &from_a in &arrivals_a[tile_a][direction] {
                    for &from_b in &arrivals_b[tile_b][direction] {
                        let distance = &mut pair.distances[from_a * width + from_b];
                        if distance.is_none() {
                            *distance = Some(steps + 1);
                            queue.push_back(((from_a, from_b), steps + 1));
                        }
                    }
                }
            }
        }
        pair
    }

    fn get(&self, positions: &[usize]) -> Option<u64> {
        self.distances[positions[self.a] * self.width + positions[self.b]]
    }
}

/// For each tile and direction, the tiles a robot could have been on before that move.
fn arrivals(maze: &Maze) -> Vec<[Vec<usize>; DIRECTIONS]> {
    let mut arrivals = vec![[const { Vec::new() }; DIRECTIONS]; maze.moves.len()];
    for (from, moves) in maze.moves.iter().enumerate() {
        for (direction, &to) in moves.iter().enumerate() {
            arrivals[to][direction].push(from);
        }
    }
    arrivals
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

    #[test]
    fn part2_example() {
        let Some(input) = crate::example("10-test.txt") else {
            return;
        };
        assert_eq!(part2(&input).as_deref(), Some("11424"));
    }

    #[test]
    fn fewest_broadcasts_per_region() {
        let Some(input) = crate::example("10-test.txt") else {
            return;
        };
        let fewest: Vec<_> = parse(&input).iter().map(fewest_broadcasts).collect();
        assert_eq!(fewest, [Some(21), Some(16), Some(34)]);
    }

    #[test]
    fn broadcasts_need_one_robot_per_maze() {
        let shared_corridor = parse_region("S@.@S");
        assert_eq!(fewest_broadcasts(&shared_corridor), None);
    }
}
