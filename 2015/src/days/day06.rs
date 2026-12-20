//! Day 6: Probably a Fire Hazard
//!
//! A million lights is small enough to simulate directly, one row slice at a time.

const SIZE: usize = 1000;

#[derive(Clone, Copy)]
enum Action {
    TurnOn,
    TurnOff,
    Toggle,
}

/// An action on a rectangle, with inclusive corners ordered so that `min <= max`.
struct Instruction {
    action: Action,
    min: (usize, usize),
    max: (usize, usize),
}

pub fn part1(input: &str) -> Option<String> {
    let lit = total_light(&parse(input)?, |action, light| match action {
        Action::TurnOn => 1,
        Action::TurnOff => 0,
        Action::Toggle => 1 - light,
    });
    Some(lit.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let brightness = total_light(&parse(input)?, |action, light| match action {
        Action::TurnOn => light + 1,
        Action::TurnOff => light.saturating_sub(1),
        Action::Toggle => light + 2,
    });
    Some(brightness.to_string())
}

fn parse(input: &str) -> Option<Vec<Instruction>> {
    input.lines().map(parse_instruction).collect()
}

fn parse_instruction(line: &str) -> Option<Instruction> {
    let (action, area) = if let Some(area) = line.strip_prefix("turn on ") {
        (Action::TurnOn, area)
    } else if let Some(area) = line.strip_prefix("turn off ") {
        (Action::TurnOff, area)
    } else {
        (Action::Toggle, line.strip_prefix("toggle ")?)
    };
    let (a, b) = area.split_once(" through ")?;
    let (a, b) = (parse_corner(a)?, parse_corner(b)?);
    Some(Instruction {
        action,
        min: (a.0.min(b.0), a.1.min(b.1)),
        max: (a.0.max(b.0), a.1.max(b.1)),
    })
}

/// Parse `x,y`, rejecting positions outside the grid.
fn parse_corner(text: &str) -> Option<(usize, usize)> {
    let (x, y) = text.split_once(',')?;
    let (x, y) = (x.trim().parse().ok()?, y.trim().parse().ok()?);
    (x < SIZE && y < SIZE).then_some((x, y))
}

/// Follow the instructions from an all-dark grid, using `apply` to get each
/// light's new value, and add up the final values.
fn total_light(instructions: &[Instruction], apply: impl Fn(Action, u32) -> u32) -> u32 {
    let mut grid = vec![[0; SIZE]; SIZE];
    for &Instruction { action, min, max } in instructions {
        for row in &mut grid[min.1..=max.1] {
            for light in &mut row[min.0..=max.0] {
                *light = apply(action, *light);
            }
        }
    }
    grid.iter().flatten().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        check_running_totals("6-test.txt", part1);
    }

    #[test]
    fn part2_example() {
        check_running_totals("6-2-test.txt", part2);
    }

    /// Each example line is an instruction, then the total after following
    /// every instruction up to and including that one.
    fn check_running_totals(name: &str, solve: fn(&str) -> Option<String>) {
        let Some(examples) = crate::example(name) else {
            return;
        };
        let mut instructions = String::new();
        for line in examples.lines() {
            let (instruction, expected) = line.rsplit_once(' ').unwrap();
            instructions += instruction;
            instructions += "\n";
            assert_eq!(solve(&instructions).as_deref(), Some(expected), "{line}");
        }
    }
}
