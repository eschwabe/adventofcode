//! Day 9: All in a Single Night
//!
//! There are few enough locations to measure every possible route with a
//! depth-first search. The work grows factorially: 8 locations give 40,320 routes.

use std::collections::HashMap;

/// Symmetric matrix of distances, indexed by location.
type Distances = Vec<Vec<u32>>;

pub fn part1(input: &str) -> Option<String> {
    let lengths = route_lengths(&parse(input)?);
    Some(lengths.iter().min()?.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let lengths = route_lengths(&parse(input)?);
    Some(lengths.iter().max()?.to_string())
}

/// Parse `A to B = distance` lines, or `None` if any pair of locations is missing.
fn parse(input: &str) -> Option<Distances> {
    let mut indexes: HashMap<&str, usize> = HashMap::new();
    let mut known: HashMap<(usize, usize), u32> = HashMap::new();

    for line in input.lines() {
        let (places, distance) = line.split_once(" = ")?;
        let (from, to) = places.split_once(" to ")?;
        let distance = distance.trim().parse().ok()?;
        let [from, to] = [from, to].map(|place| {
            let next = indexes.len();
            *indexes.entry(place).or_insert(next)
        });
        known.insert((from, to), distance);
        known.insert((to, from), distance);
    }

    let count = indexes.len();
    (0..count)
        .map(|from| {
            (0..count)
                .map(|to| match from == to {
                    true => Some(0),
                    false => known.get(&(from, to)).copied(),
                })
                .collect()
        })
        .collect()
}

/// Length of every route that visits each location exactly once.
fn route_lengths(distances: &Distances) -> Vec<u32> {
    let mut lengths = Vec::new();
    let mut unvisited: Vec<usize> = (0..distances.len()).collect();
    for i in 0..unvisited.len() {
        let start = unvisited.swap_remove(i);
        extend_route(distances, start, 0, &mut unvisited, &mut lengths);
        restore(&mut unvisited, i, start);
    }
    lengths
}

/// Continue a route from `current` through every order of the `unvisited` locations.
fn extend_route(
    distances: &Distances,
    current: usize,
    length: u32,
    unvisited: &mut Vec<usize>,
    lengths: &mut Vec<u32>,
) {
    if unvisited.is_empty() {
        lengths.push(length);
        return;
    }
    for i in 0..unvisited.len() {
        let next = unvisited.swap_remove(i);
        let length = length + distances[current][next];
        extend_route(distances, next, length, unvisited, lengths);
        restore(unvisited, i, next);
    }
}

/// Undo `swap_remove(index)`, which returned `item`.
fn restore(items: &mut Vec<usize>, index: usize, item: usize) {
    items.push(item);
    let last = items.len() - 1;
    items.swap(index, last);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("9-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("605"));
    }

    #[test]
    fn part2_example() {
        let Some(input) = crate::example("9-test.txt") else {
            return;
        };
        assert_eq!(part2(&input).as_deref(), Some("982"));
    }
}
