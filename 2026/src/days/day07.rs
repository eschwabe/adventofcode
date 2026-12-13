//! Day 7: Lava Flows
//!
//! Every instruction is a linear equation in the locations' coordinates, so find a location by
//! eliminating all the others. Substituting known values is enough for part 1, but in part 2
//! `X` depends on locations that can't be found individually and only cancel out together.
//!
//! The real input defines some locations more than once. The puzzle doesn't mention this; we
//! assume definitions never contradict each other.

use std::collections::BTreeMap;

// Wide integers, because elimination multiplies coefficients together.
type Point = (i128, i128);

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

/// The sum of each location times its (non-zero) coefficient equals `total`.
///
/// The x and y equations always share coefficients, so one `Equation` holds both.
struct Equation<'a> {
    coefficients: BTreeMap<&'a str, i128>,
    total: Point,
}

impl<'a> Equation<'a> {
    fn new(instruction: &Instruction<'a>) -> Self {
        let name = instruction.name;
        let (terms, total) = match instruction.rule {
            Rule::At(point) => (vec![(name, 1)], point),
            Rule::From(offset, origin) => (vec![(name, 1), (origin, -1)], offset),
            Rule::Between(a, b) => (vec![(name, 2), (a, -1), (b, -1)], (0, 0)),
        };
        let mut coefficients = BTreeMap::new();
        for (location, coefficient) in terms {
            *coefficients.entry(location).or_insert(0) += coefficient;
        }
        coefficients.retain(|_, c| *c != 0);
        Equation {
            coefficients,
            total,
        }
    }

    fn coefficient(&self, location: &str) -> i128 {
        self.coefficients.get(location).copied().unwrap_or(0)
    }

    /// Cancel `location` out of this equation by subtracting a multiple of `other`.
    fn eliminate(&mut self, location: &str, other: &Equation<'a>) {
        let ours = self.coefficient(location);
        if ours == 0 {
            return;
        }
        let theirs = other.coefficient(location);
        let combine = |a: i128, b: i128| {
            let (a, b) = (a.checked_mul(theirs), b.checked_mul(ours));
            a.zip(b)
                .and_then(|(a, b)| a.checked_sub(b))
                .expect("coefficients should fit in an i128")
        };

        for name in other.coefficients.keys() {
            self.coefficients.entry(name).or_insert(0);
        }
        for (name, c) in &mut self.coefficients {
            *c = combine(*c, other.coefficient(name));
        }
        self.coefficients.retain(|_, c| *c != 0);
        self.total = (
            combine(self.total.0, other.total.0),
            combine(self.total.1, other.total.1),
        );
        self.reduce();
    }

    /// Divide out any common factor, to keep the numbers small.
    fn reduce(&mut self) {
        let factor = self
            .coefficients
            .values()
            .fold(gcd(self.total.0, self.total.1), |acc, &c| gcd(acc, c));
        if factor > 1 {
            self.coefficients.values_mut().for_each(|c| *c /= factor);
            self.total = (self.total.0 / factor, self.total.1 / factor);
        }
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// Find the target's coordinates, or `None` if the instructions don't determine them as whole
/// numbers.
fn locate(instructions: &[Instruction], target: &str) -> Option<Point> {
    // Each solved equation is paired with the location it eliminates from later ones.
    let mut solved: Vec<(&str, Equation)> = Vec::new();
    for instruction in instructions {
        let mut equation = Equation::new(instruction);
        for (location, other) in &solved {
            equation.eliminate(location, other);
        }
        // Leave the target until last: an equation with nothing else left gives the answer.
        let other_location = equation.coefficients.keys().find(|&&name| name != target);
        if let Some(&location) = other_location {
            solved.push((location, equation));
        } else if let Some(&coefficient) = equation.coefficients.get(target) {
            let (x, y) = equation.total;
            let is_whole = x % coefficient == 0 && y % coefficient == 0;
            return is_whole.then_some((x / coefficient, y / coefficient));
        }
    }
    None
}

fn solve(input: &str, target: &str) -> Option<String> {
    let (x, y) = locate(&parse(input)?, target)?;
    Some(format!("{x},{y}"))
}

pub fn part1(input: &str) -> Option<String> {
    solve(input, "SHOVEL")
}

pub fn part2(input: &str) -> Option<String> {
    solve(input, "X")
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

    #[test]
    fn part2_unknown_location_cancels_out() {
        // H can't be located, but Q + PB doesn't depend on it.
        let input =
            "X is between Q and PB\nQ is +2,+4 from H\nM is between H and PB\nM is at 10,20\n";
        assert_eq!(part2(input).as_deref(), Some("11,22"));
        assert_eq!(locate(&parse(input).unwrap(), "H"), None);
    }

    #[test]
    fn works_backwards_from_a_midpoint() {
        let input = "M is at 10,20\nM is between A and X\nA is at 4,5\n";
        assert_eq!(part2(input).as_deref(), Some("16,35"));
    }

    #[test]
    fn fractional_coordinates_are_not_rounded() {
        let input = "X is between A and B\nA is at 1,0\nB is at 2,0\n";
        assert_eq!(part2(input), None);
    }
}
