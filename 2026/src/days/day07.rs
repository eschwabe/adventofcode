//! Day 7: Lava Flows
//!
//! Sweep the instructions repeatedly, recording each location whose references are already
//! known, until the target turns up or a sweep learns nothing new.
//!
//! The real input defines some locations more than once, and some of those definitions lead
//! nowhere. The puzzle doesn't mention this; we assume definitions never contradict each
//! other, so the first one that can be resolved wins.

use std::collections::HashMap;

type Point = (i64, i64);

/// How a location's coordinates are described.
enum Rule<'a> {
    At(Point),
    From(Point, &'a str),
    Between(&'a str, &'a str),
}

struct Instruction<'a> {
    name: &'a str,
    rule: Rule<'a>,
}

/// Parse every instruction, or `None` if any line isn't in a recognised form.
fn parse(input: &str) -> Option<Vec<Instruction<'_>>> {
    input.lines().map(parse_instruction).collect()
}

fn parse_instruction(line: &str) -> Option<Instruction<'_>> {
    let (name, description) = line.split_once(" is ")?;
    let rule = if let Some(point) = description.strip_prefix("at ") {
        Rule::At(parse_point(point)?)
    } else if let Some(names) = description.strip_prefix("between ") {
        let (a, b) = names.split_once(" and ")?;
        Rule::Between(a, b)
    } else {
        let (offset, origin) = description.split_once(" from ")?;
        Rule::From(parse_point(offset)?, origin)
    };
    Some(Instruction { name, rule })
}

fn parse_point(text: &str) -> Option<Point> {
    let (x, y) = text.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

/// Find the target's coordinates, or `None` if the instructions don't determine them.
fn locate(instructions: &[Instruction], target: &str) -> Option<Point> {
    let mut known = HashMap::new();
    while !known.contains_key(target) {
        let known_before = known.len();
        for Instruction { name, rule } in instructions {
            if !known.contains_key(name)
                && let Some(point) = resolve(rule, &known)
            {
                known.insert(*name, point);
            }
        }
        if known.len() == known_before {
            return None;
        }
    }
    known.get(target).copied()
}

/// Apply a rule, if every location it refers to is known.
fn resolve(rule: &Rule, known: &HashMap<&str, Point>) -> Option<Point> {
    match rule {
        Rule::At(point) => Some(*point),
        Rule::From((dx, dy), origin) => {
            let (x, y) = known.get(origin)?;
            Some((x + dx, y + dy))
        }
        Rule::Between(a, b) => {
            let (ax, ay) = known.get(a)?;
            let (bx, by) = known.get(b)?;
            Some((halfway(*ax, *bx)?, halfway(*ay, *by)?))
        }
    }
}

/// The exact midpoint, or `None` if it isn't a whole number (rounding would be wrong).
fn halfway(a: i64, b: i64) -> Option<i64> {
    let sum = a + b;
    (sum % 2 == 0).then_some(sum / 2)
}

pub fn part1(input: &str) -> Option<String> {
    let (x, y) = locate(&parse(input)?, "SHOVEL")?;
    Some(format!("{x},{y}"))
}

pub fn part2(_input: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("7-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("10185,13797"));
    }

    #[test]
    fn example_intermediate_locations() {
        let Some(input) = crate::example("7-test.txt") else {
            return;
        };
        let instructions = parse(&input).unwrap();
        assert_eq!(locate(&instructions, "B"), Some((10623, 13546)));
        assert_eq!(locate(&instructions, "D"), Some((10501, 13717)));
        assert_eq!(locate(&instructions, "C"), Some((10410, 13777)));
        assert_eq!(locate(&instructions, "G"), None);
    }

    #[test]
    fn uses_whichever_definition_can_be_resolved() {
        let input = "SHOVEL is +1,+1 from LOST\nSHOVEL is -2,+8 from X\nX is at 5,5\n";
        assert_eq!(part1(input).as_deref(), Some("3,13"));
    }
}
