//! Day 6: Obscured Airfield
//!
//! Walking distance in a full grid is Manhattan distance, so the middle light is the only
//! one at the same distance from all four corners, and the corners are the lights with two wires.
//! Distances from two adjacent corners also give every light its grid coordinates, leaving only
//! eight orientations to try against the known positions.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};

type Wires = HashMap<u32, HashSet<u32>>;
type Distances = HashMap<u32, i32>;
type Point = (i32, i32);

/// Lights whose final coordinates the puzzle gives for the real input.
const ANCHORS: [(u32, Point); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

pub fn part1(input: &str) -> Option<String> {
    middle(&parse(input)?).map(|light| light.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let (x, y) = locate(&parse(input)?, &ANCHORS, 2026)?;
    Some(format!("{x},{y}"))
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
    let [first, others @ ..] = corner_distances(wires)?;
    let mut equidistant = first
        .iter()
        .filter(|(light, distance)| others.iter().all(|d| d.get(light) == Some(distance)))
        .map(|(&light, _)| light);
    let light = equidistant.next()?;
    equidistant.next().is_none().then_some(light)
}

/// Where `target` ends up once the grid is turned, flipped and shifted to fit the anchors.
///
/// Assumes neighbouring lights are one unit apart along the axes; if not, nothing fits.
fn locate(wires: &Wires, anchors: &[(u32, Point)], target: u32) -> Option<Point> {
    const ORIENTATIONS: [fn(Point) -> Point; 8] = [
        |(x, y)| (x, y),
        |(x, y)| (-x, y),
        |(x, y)| (x, -y),
        |(x, y)| (-x, -y),
        |(x, y)| (y, x),
        |(x, y)| (-y, x),
        |(x, y)| (y, -x),
        |(x, y)| (-y, -x),
    ];

    let positions = layout(wires)?;
    let target = *positions.get(&target)?;
    let anchors: Vec<(Point, Point)> = anchors
        .iter()
        .map(|(light, goal)| Some((*positions.get(light)?, *goal)))
        .collect::<Option<_>>()?;
    let &(first, first_goal) = anchors.first()?;

    ORIENTATIONS.iter().find_map(|orient| {
        // Pin the first anchor to its goal, then see whether the others land on theirs.
        let (pin_x, pin_y) = orient(first);
        let place = |point| {
            let (x, y) = orient(point);
            (x - pin_x + first_goal.0, y - pin_y + first_goal.1)
        };
        anchors
            .iter()
            .all(|&(point, goal)| place(point) == goal)
            .then(|| place(target))
    })
}

/// Give every light grid coordinates, with an arbitrary corner as the origin.
///
/// On a grid of side `s + 1`, a light is `x + y` from the origin and `(s - x) + y` from the
/// corner at the far end of the x axis, which is enough to recover both coordinates.
fn layout(wires: &Wires) -> Option<HashMap<u32, Point>> {
    let [from_origin, others @ ..] = corner_distances(wires)?;
    // The nearest other corners are the two adjacent ones; either can end the x axis.
    let (x_end, &side) = from_origin
        .iter()
        .filter(|&(light, &distance)| distance > 0 && wires[light].len() == 2)
        .min_by_key(|&(_, &distance)| distance)?;
    let from_x_end = others.iter().find(|d| d.get(x_end) == Some(&0))?;
    from_origin
        .iter()
        .map(|(&light, &distance)| {
            let x = (distance - from_x_end.get(&light)? + side) / 2;
            Some((light, (x, distance - x)))
        })
        .collect()
}

/// Distances to every light from each of the four corners, which are the lights with two wires.
fn corner_distances(wires: &Wires) -> Option<[Distances; 4]> {
    wires
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&corner, _)| distances(wires, corner))
        .collect::<Vec<_>>()
        .try_into()
        .ok()
}

/// Number of wires on the shortest route from `start` to each light.
fn distances(wires: &Wires, start: u32) -> Distances {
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

    #[test]
    fn part2_example() {
        let Some(input) = crate::example("6-test.txt") else {
            return;
        };
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        let wires = parse(&input).unwrap();
        assert_eq!(locate(&wires, &anchors, 7), Some((12, 22)));
    }
}
