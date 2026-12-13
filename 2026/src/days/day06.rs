//! Day 6: Obscured Airfield
//!
//! Walking distance in a full grid is Manhattan distance, so the middle light is the only
//! one at the same distance from all four corners, and the corners are the lights with two wires.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};

type Wires = HashMap<u32, HashSet<u32>>;

pub fn part1(input: &str) -> Option<String> {
    middle(&parse(input)?).map(|light| light.to_string())
}

pub fn part2(_input: &str) -> Option<String> {
    None
}

/// Map each light to its neighbours, recording every wire in both directions.
fn parse(input: &str) -> Option<Wires> {
    let mut wires = Wires::new();
    for line in input.lines() {
        let (light, neighbours) = line.split_once('-')?;
        let light = light.parse().ok()?;
        for neighbour in neighbours.split(',') {
            let neighbour = neighbour.parse().ok()?;
            wires.entry(light).or_default().insert(neighbour);
            wires.entry(neighbour).or_default().insert(light);
        }
    }
    Some(wires)
}

/// The light equally far from all four corners, or `None` if there isn't exactly one.
fn middle(wires: &Wires) -> Option<u32> {
    let from_corners: Vec<_> = wires
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&corner, _)| distances(wires, corner))
        .collect();
    let [first, others @ ..] = from_corners.as_slice() else {
        return None;
    };
    if others.len() != 3 {
        return None;
    }
    let mut equidistant = first
        .iter()
        .filter(|(light, distance)| others.iter().all(|d| d.get(light) == Some(distance)))
        .map(|(&light, _)| light);
    let light = equidistant.next()?;
    equidistant.next().is_none().then_some(light)
}

/// Number of wires on the shortest route from `start` to each light.
fn distances(wires: &Wires, start: u32) -> HashMap<u32, usize> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(light) = queue.pop_front() {
        let next = distances[&light] + 1;
        for &neighbour in &wires[&light] {
            if let Entry::Vacant(entry) = distances.entry(neighbour) {
                entry.insert(next);
                queue.push_back(neighbour);
            }
        }
    }
    distances
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("6-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("6"));
    }
}
