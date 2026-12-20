//! Day 13: Knights of the Dinner Table
//!
//! What matters about two neighbours is their combined change in happiness, so
//! the table is a closed loop over symmetric weights. Rotating the table changes
//! nothing, so one guest stays put while a depth-first search tries every order
//! of the rest: 8 guests give 5,040 arrangements.

use std::collections::HashMap;

/// Symmetric matrix of the combined change in happiness when two guests sit together.
type Happiness = Vec<Vec<i32>>;

pub fn part1(input: &str) -> Option<String> {
    let happiness = parse(input)?;
    Some(best_seating(&happiness)?.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let mut happiness = parse(input)?;
    add_neutral_guest(&mut happiness);
    Some(best_seating(&happiness)?.to_string())
}

/// Parse one opinion per line, or `None` if any guest's opinion of another is missing.
fn parse(input: &str) -> Option<Happiness> {
    let mut indexes: HashMap<&str, usize> = HashMap::new();
    let mut opinions: HashMap<(usize, usize), i32> = HashMap::new();

    for line in input.lines() {
        let (guest, rest) = line.split_once(" would ")?;
        let (change, neighbour) = rest.split_once(" happiness units by sitting next to ")?;
        let change: i32 = match change.split_once(' ')? {
            ("gain", units) => units.parse().ok()?,
            ("lose", units) => -units.parse().ok()?,
            _ => return None,
        };
        let [guest, neighbour] = [guest, neighbour.trim_end().strip_suffix('.')?].map(|name| {
            let next = indexes.len();
            *indexes.entry(name).or_insert(next)
        });
        opinions.insert((guest, neighbour), change);
    }

    let count = indexes.len();
    (0..count)
        .map(|a| {
            (0..count)
                .map(|b| match a == b {
                    true => Some(0),
                    false => Some(opinions.get(&(a, b))? + opinions.get(&(b, a))?),
                })
                .collect()
        })
        .collect()
}

/// Add a guest who makes no difference to anyone they sit next to.
fn add_neutral_guest(happiness: &mut Happiness) {
    for row in happiness.iter_mut() {
        row.push(0);
    }
    happiness.push(vec![0; happiness.len() + 1]);
}

/// Greatest total change in happiness around the table, or `None` without guests.
fn best_seating(happiness: &Happiness) -> Option<i32> {
    let mut unseated: Vec<usize> = (1..happiness.len()).collect();
    (!happiness.is_empty()).then(|| best_from(happiness, 0, &mut unseated))
}

/// Best change from seating everyone in `unseated` after `current`, then closing
/// the loop back to guest 0.
fn best_from(happiness: &Happiness, current: usize, unseated: &mut Vec<usize>) -> i32 {
    let mut best = None;
    for i in 0..unseated.len() {
        let next = unseated.swap_remove(i);
        let total = happiness[current][next] + best_from(happiness, next, unseated);
        best = best.max(Some(total));

        // Undo the `swap_remove`.
        unseated.push(next);
        let last = unseated.len() - 1;
        unseated.swap(i, last);
    }
    best.unwrap_or(happiness[current][0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("13-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("330"));
    }

    /// The puzzle gives no answer for this one. The neutral guest replaces one
    /// pair of neighbours, and by hand the best line of four guests scores 286.
    #[test]
    fn part2_example() {
        let Some(input) = crate::example("13-test.txt") else {
            return;
        };
        assert_eq!(part2(&input).as_deref(), Some("286"));
    }
}
