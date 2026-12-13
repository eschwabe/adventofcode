//! Day 12: Unfathomable Workshop
//!
//! The full map is far too big to build, but each room only matters through the
//! steps between its four doors. A template of rooms with known door-to-door
//! steps is itself a room with known door-to-door steps, so each level of
//! expansion is computed from the level below it.
//!
//! This relies on two things the puzzle doesn't guarantee, so both are checked:
//! every mundane door is in the middle of its wall, and the only ways through a
//! filled template are via the middle rooms of its sides. The other openings
//! along the border are dead ends.
//!
//! Part 2 has no puzzle of its own: its star only needs every other star.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

const RECURSIVE_EXPANSIONS: usize = 8;

const EAST: usize = 1;
const WEST: usize = 3;
/// Row and column offsets for north, east, south and west.
const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

type Position = (usize, usize);

/// Fewest steps between each pair of a room's doors, if they connect.
type DoorSteps = [[Option<u64>; 4]; 4];

struct Room {
    /// Recursive mode: the index of the room deployed in each position.
    template: Vec<Vec<usize>>,
    /// Mundane mode: true where the floor is empty.
    floor: Vec<Vec<bool>>,
}

struct Schematic {
    rooms: Vec<Room>,
    start: usize,
    size: usize,
}

pub fn part1(input: &str) -> Option<String> {
    let schematic = parse(input)?;
    fewest_steps(&schematic, RECURSIVE_EXPANSIONS).map(|steps| steps.to_string())
}

/// Read the schematic, or `None` if it isn't a set of equally sized square rooms.
fn parse(input: &str) -> Option<Schematic> {
    let mut names = HashMap::new();
    let mut diagrams: Vec<Vec<&str>> = Vec::new();
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some(rest) = line.strip_prefix("Room \"") {
            let name = rest.strip_suffix("\":")?.parse::<char>().ok()?;
            names.insert(name, diagrams.len());
            diagrams.push(Vec::new());
        } else {
            diagrams.last_mut()?.push(line);
        }
    }

    let size = diagrams.first()?.first()?.len();
    let rooms = diagrams
        .iter()
        .map(|lines| {
            if lines.len() != 2 * size || lines.iter().any(|line| line.len() != size) {
                return None;
            }
            let (template, floor) = lines.split_at(size);
            Some(Room {
                template: template
                    .iter()
                    .map(|line| line.chars().map(|name| names.get(&name).copied()).collect())
                    .collect::<Option<_>>()?,
                floor: floor
                    .iter()
                    .map(|line| line.chars().map(|cell| cell == '.').collect())
                    .collect(),
            })
        })
        .collect::<Option<_>>()?;

    Some(Schematic {
        rooms,
        start: *names.get(&'T')?,
        size,
    })
}

/// Fewest steps from the left edge to the right edge of the finished map.
fn fewest_steps(schematic: &Schematic, expansions: usize) -> Option<u64> {
    let Schematic { rooms, start, size } = schematic;
    let mut door_steps: Vec<DoorSteps> = rooms
        .iter()
        .map(|room| mundane_door_steps(&room.floor, *size))
        .collect::<Option<_>>()?;

    // The starting template is one level of its own, before any expansion.
    for _ in 0..=expansions {
        door_steps = rooms
            .iter()
            .map(|room| template_door_steps(&room.template, &door_steps, *size))
            .collect::<Option<_>>()?;
    }
    door_steps[*start][WEST][EAST]
}

/// Steps between the doors of a mundane room, or `None` if any wall's only
/// opening isn't in the middle.
fn mundane_door_steps(floor: &[Vec<bool>], size: usize) -> Option<DoorSteps> {
    let middle = size / 2;
    let mut door_steps = DoorSteps::default();
    for (side, steps_from) in door_steps.iter_mut().enumerate() {
        let is_middle_only = (0..size).all(|offset| {
            let (row, col) = border_position(side, offset, size);
            floor[row][col] == (offset == middle)
        });
        if !is_middle_only {
            return None;
        }

        let steps = floor_steps(floor, border_position(side, middle, size), size);
        for (other, steps_to) in steps_from.iter_mut().enumerate() {
            let (row, col) = border_position(other, middle, size);
            *steps_to = steps[row][col];
        }
    }
    Some(door_steps)
}

/// Breadth-first search over empty floor.
fn floor_steps(floor: &[Vec<bool>], start: Position, size: usize) -> Vec<Vec<Option<u64>>> {
    let mut steps = vec![vec![None; size]; size];
    steps[start.0][start.1] = Some(0);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((position, so_far)) = queue.pop_front() {
        for direction in 0..DIRECTIONS.len() {
            if let Some((row, col)) = neighbour(position, direction, size)
                && floor[row][col]
                && steps[row][col].is_none()
            {
                steps[row][col] = Some(so_far + 1);
                queue.push_back(((row, col), so_far + 1));
            }
        }
    }
    steps
}

/// Steps between the middle doors of a template filled with rooms whose own
/// door steps are known, or `None` if any other border door leads anywhere.
fn template_door_steps(
    template: &[Vec<usize>],
    inner: &[DoorSteps],
    size: usize,
) -> Option<DoorSteps> {
    let middle = size / 2;
    let mut door_steps = DoorSteps::default();
    for (from, steps_from) in door_steps.iter_mut().enumerate() {
        for from_offset in 0..size {
            let start = border_position(from, from_offset, size);
            let steps = template_steps(template, inner, start, from, size);
            for (to, steps_to) in steps_from.iter_mut().enumerate() {
                for to_offset in 0..size {
                    let (row, col) = border_position(to, to_offset, size);
                    let reached = steps[row][col][to];
                    if from_offset == middle && to_offset == middle {
                        *steps_to = reached;
                    } else if reached.is_some() && (from, from_offset) != (to, to_offset) {
                        return None;
                    }
                }
            }
        }
    }
    Some(door_steps)
}

/// Dijkstra over the doors of the rooms in a template, starting at one door.
fn template_steps(
    template: &[Vec<usize>],
    inner: &[DoorSteps],
    start: Position,
    start_side: usize,
    size: usize,
) -> Vec<Vec<[Option<u64>; 4]>> {
    let mut steps = vec![vec![[None; 4]; size]; size];
    let mut queue = BinaryHeap::from([Reverse((0, start, start_side))]);
    while let Some(Reverse((so_far, (row, col), side))) = queue.pop() {
        if steps[row][col][side].is_some() {
            continue;
        }
        steps[row][col][side] = Some(so_far);

        let through_room = inner[template[row][col]][side];
        for (other, cost) in through_room.into_iter().enumerate() {
            if let Some(cost) = cost {
                queue.push(Reverse((so_far + cost, (row, col), other)));
            }
        }
        if let Some(next) = neighbour((row, col), side, size) {
            queue.push(Reverse((so_far + 1, next, opposite(side))));
        }
    }
    steps
}

fn opposite(side: usize) -> usize {
    (side + 2) % DIRECTIONS.len()
}

/// The position `offset` along one side of a square grid.
fn border_position(side: usize, offset: usize, size: usize) -> Position {
    match side {
        0 => (0, offset),
        EAST => (offset, size - 1),
        2 => (size - 1, offset),
        _ => (offset, 0),
    }
}

/// The adjacent position, unless it is outside the square grid.
fn neighbour((row, col): Position, direction: usize, size: usize) -> Option<Position> {
    let (d_row, d_col) = DIRECTIONS[direction];
    let next = (
        row.checked_add_signed(d_row)?,
        col.checked_add_signed(d_col)?,
    );
    (next.0 < size && next.1 < size).then_some(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build the map of room indices the slow way.
    fn expand(schematic: &Schematic, expansions: usize) -> Vec<Vec<usize>> {
        let mut map = schematic.rooms[schematic.start].template.clone();
        for _ in 0..expansions {
            map = deploy(&map, schematic, |room| &room.template);
        }
        map
    }

    /// Replace every room in the map with one of its diagrams.
    fn deploy<T: Copy>(
        map: &[Vec<usize>],
        schematic: &Schematic,
        diagram: impl Fn(&Room) -> &Vec<Vec<T>>,
    ) -> Vec<Vec<T>> {
        let mut deployed = Vec::new();
        for rooms in map {
            for row in 0..schematic.size {
                let cells = rooms
                    .iter()
                    .flat_map(|&room| diagram(&schematic.rooms[room])[row].iter().copied());
                deployed.push(cells.collect());
            }
        }
        deployed
    }

    /// Walk the whole deployed map from the left edge to the right edge.
    fn walk(floor: &[Vec<bool>]) -> Option<u64> {
        let size = floor.len();
        let mut seen = vec![vec![false; size]; size];
        let mut queue = VecDeque::new();
        for row in (0..size).filter(|&row| floor[row][0]) {
            seen[row][0] = true;
            queue.push_back(((row, 0), 0));
        }
        while let Some((position, steps)) = queue.pop_front() {
            if position.1 == size - 1 {
                return Some(steps);
            }
            for direction in 0..DIRECTIONS.len() {
                if let Some((row, col)) = neighbour(position, direction, size)
                    && floor[row][col]
                    && !seen[row][col]
                {
                    seen[row][col] = true;
                    queue.push_back(((row, col), steps + 1));
                }
            }
        }
        None
    }

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("12-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("19472200"));
    }

    #[test]
    fn example_without_expansion() {
        let Some(input) = crate::example("12-test.txt") else {
            return;
        };
        let schematic = parse(&input).unwrap();
        assert_eq!(fewest_steps(&schematic, 0), Some(40));
    }

    #[test]
    fn example_maps() {
        let (Some(input), Some(mundane), Some(expanded)) = (
            crate::example("12-test.txt"),
            crate::example("12-2-test.txt"),
            crate::example("12-3-test.txt"),
        ) else {
            return;
        };
        let schematic = parse(&input).unwrap();

        let floor = deploy(&expand(&schematic, 0), &schematic, |room| &room.floor);
        let expected: Vec<Vec<bool>> = mundane
            .lines()
            .map(|line| line.chars().map(|cell| cell == '.').collect())
            .collect();
        assert_eq!(floor, expected);

        // The example lists its rooms in this order.
        let expected: Vec<Vec<usize>> = expanded
            .lines()
            .map(|line| line.chars().map(|c| "Tt92".find(c).unwrap()).collect())
            .collect();
        assert_eq!(expand(&schematic, 1), expected);
    }

    #[test]
    fn matches_walking_the_whole_map() {
        let Some(input) = crate::example("12-test.txt") else {
            return;
        };
        let schematic = parse(&input).unwrap();
        for expansions in 0..=2 {
            let floor = deploy(&expand(&schematic, expansions), &schematic, |room| {
                &room.floor
            });
            assert_eq!(fewest_steps(&schematic, expansions), walk(&floor));
        }
    }
}
