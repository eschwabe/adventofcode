//! Day 3: Foggy Forest
//!
//! Squares are grid-aligned, so a pair of trees in the same row fixes the top
//! edge, and only the two corners directly below it need checking.

/// Returns the map as rows of cells, `true` where there is a tree.
fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line.bytes().map(|cell| cell == b'#').collect())
        .collect()
}

fn count_squares(trees: &[Vec<bool>]) -> usize {
    let is_tree = |row: usize, col: usize| {
        trees
            .get(row)
            .and_then(|cells| cells.get(col))
            .is_some_and(|&tree| tree)
    };

    let mut count = 0;
    for (row, cells) in trees.iter().enumerate() {
        for left in (0..cells.len()).filter(|&col| cells[col]) {
            count += (left + 1..cells.len())
                .filter(|&right| {
                    let bottom = row + (right - left);
                    cells[right] && is_tree(bottom, left) && is_tree(bottom, right)
                })
                .count();
        }
    }
    count
}

pub fn part1(input: &str) -> Option<String> {
    Some(count_squares(&parse(input)).to_string())
}

pub fn part2(_input: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        let examples = [
            ("3-test.txt", "1"),
            ("3-2-test.txt", "1"),
            ("3-3-test.txt", "1"),
            ("3-4-test.txt", "1"),
            ("3-5-test.txt", "2"),
            ("3-6-test.txt", "2"),
            ("3-7-test.txt", "2"),
            ("3-8-test.txt", "2"),
            ("3-9-test.txt", "5"),
            ("3-10-test.txt", "30"),
        ];
        for (name, expected) in examples {
            let Some(input) = crate::example(name) else {
                continue;
            };
            assert_eq!(part1(&input).as_deref(), Some(expected), "{name}");
        }
    }
}
