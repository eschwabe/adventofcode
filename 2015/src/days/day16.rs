//! Day 16: Aunt Sue
//!
//! Each remembered count either fits the machine's reading or rules that Sue
//! out; forgotten compounds say nothing, so only the listed ones are checked.

pub fn part1(input: &str) -> Option<String> {
    find_sue(input, |_, remembered, reading| remembered == reading)
}

pub fn part2(input: &str) -> Option<String> {
    find_sue(input, |compound, remembered, reading| match compound {
        "cats" | "trees" => remembered > reading,
        "pomeranians" | "goldfish" => remembered < reading,
        _ => remembered == reading,
    })
}

struct Sue<'a> {
    number: u32,
    /// Compound names with the count remembered for each.
    remembered: Vec<(&'a str, u32)>,
}

/// The machine's reading for a compound, as given in the puzzle.
fn reading(compound: &str) -> Option<u32> {
    Some(match compound {
        "children" => 3,
        "cats" => 7,
        "samoyeds" => 2,
        "pomeranians" => 3,
        "akitas" => 0,
        "vizslas" => 0,
        "goldfish" => 5,
        "trees" => 3,
        "cars" => 2,
        "perfumes" => 1,
        _ => return None,
    })
}

/// The number of the only Sue whose every remembered count fits, where
/// `fits` takes a compound, its remembered count and the machine's reading.
///
/// `None` if no Sue matches or if several do.
fn find_sue(input: &str, fits: fn(&str, u32, u32) -> bool) -> Option<String> {
    let sues = parse(input)?;
    let mut matching = sues.iter().filter(|sue| {
        sue.remembered.iter().all(|&(compound, count)| {
            reading(compound).is_some_and(|reading| fits(compound, count, reading))
        })
    });
    let sue = matching.next()?;
    matching.next().is_none().then(|| sue.number.to_string())
}

fn parse(input: &str) -> Option<Vec<Sue<'_>>> {
    input.lines().map(parse_sue).collect()
}

/// Parses `Sue <number>: <compound>: <count>, <compound>: <count>, ...`.
fn parse_sue(line: &str) -> Option<Sue<'_>> {
    let (number, remembered) = line.trim().strip_prefix("Sue ")?.split_once(": ")?;
    let remembered = remembered
        .split(", ")
        .map(|item| {
            let (compound, count) = item.split_once(": ")?;
            // An unknown compound means bad input, not a Sue who doesn't match.
            reading(compound)?;
            Some((compound, count.parse().ok()?))
        })
        .collect::<Option<_>>()?;
    Some(Sue {
        number: number.parse().ok()?,
        remembered,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // The puzzle has no example, so these lists are made up.

    #[test]
    fn part1_needs_exact_counts() {
        let input = "Sue 1: cars: 2, akitas: 1\nSue 2: cars: 2, akitas: 0\nSue 3: cats: 8\n";
        assert_eq!(part1(input).as_deref(), Some("2"));
    }

    #[test]
    fn part2_treats_some_readings_as_bounds() {
        let input = "Sue 1: cats: 7, cars: 2\nSue 2: goldfish: 5\nSue 3: trees: 4, pomeranians: 2\n\
                     Sue 4: trees: 4, cars: 3\n";
        assert_eq!(part2(input).as_deref(), Some("3"));
    }

    #[test]
    fn ambiguous_or_bad_input_has_no_answer() {
        assert_eq!(part1("Sue 1: cars: 2\nSue 2: cats: 7\n"), None);
        assert_eq!(part1("Sue 1: cars: 2\nSue 2: hamsters: 1\n"), None);
        assert_eq!(part1(""), None);
    }
}
