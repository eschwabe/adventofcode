//! Day 18: Like a GIF For Your Yard
//!
//! Conway's Game of Life on a bounded grid: small enough to simulate directly.

const STEPS: usize = 100;

/// Rows of lights, all the same length; `true` is on.
type Grid = Vec<Vec<bool>>;

pub fn part1(input: &str) -> Option<String> {
    let mut grid = parse(input)?;
    for _ in 0..STEPS {
        grid = step(&grid);
    }
    Some(count_lit(&grid).to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let mut grid = with_corners_lit(parse(input)?);
    for _ in 0..STEPS {
        grid = step_with_stuck_corners(&grid);
    }
    Some(count_lit(&grid).to_string())
}

fn parse(input: &str) -> Option<Grid> {
    let grid: Grid = input
        .lines()
        .map(|line| line.chars().map(parse_light).collect())
        .collect::<Option<_>>()?;
    let width = grid.first()?.len();
    (width > 0 && grid.iter().all(|row| row.len() == width)).then_some(grid)
}

fn parse_light(c: char) -> Option<bool> {
    match c {
        '#' => Some(true),
        '.' => Some(false),
        _ => None,
    }
}

/// The next configuration, with every light updated simultaneously.
fn step(grid: &Grid) -> Grid {
    let next_light = |y: usize, x: usize| {
        matches!(
            (grid[y][x], lit_neighbors(grid, y, x)),
            (true, 2 | 3) | (false, 3)
        )
    };
    (0..grid.len())
        .map(|y| (0..grid[y].len()).map(|x| next_light(y, x)).collect())
        .collect()
}

/// Like `step`, but the four corner lights can't be turned off.
fn step_with_stuck_corners(grid: &Grid) -> Grid {
    with_corners_lit(step(grid))
}

fn with_corners_lit(mut grid: Grid) -> Grid {
    // Parsing guarantees at least one row and one column.
    let (bottom, right) = (grid.len() - 1, grid[0].len() - 1);
    for (y, x) in [(0, 0), (0, right), (bottom, 0), (bottom, right)] {
        grid[y][x] = true;
    }
    grid
}

/// How many of the up to eight lights around `(y, x)` are on.
fn lit_neighbors(grid: &Grid, y: usize, x: usize) -> usize {
    let rows = y.saturating_sub(1)..(y + 2).min(grid.len());
    let columns = x.saturating_sub(1)..(x + 2).min(grid[y].len());
    let lit_in_block = grid[rows]
        .iter()
        .flat_map(|row| &row[columns.clone()])
        .filter(|&&light| light)
        .count();
    lit_in_block - usize::from(grid[y][x])
}

fn count_lit(grid: &Grid) -> usize {
    grid.iter().flatten().filter(|&&light| light).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        check_frames("18-test.txt", step, 4);
    }

    #[test]
    fn part2_example() {
        check_frames("18-2-test.txt", step_with_stuck_corners, 17);
    }

    /// Each example is the grid after every step, starting with the initial
    /// state, separated by blank lines.
    fn check_frames(name: &str, advance: fn(&Grid) -> Grid, expected_lit: usize) {
        let Some(example) = crate::example(name) else {
            return;
        };
        let frames: Vec<Grid> = example
            .split("\n\n")
            .map(|frame| parse(frame).unwrap())
            .collect();
        for pair in frames.windows(2) {
            assert_eq!(advance(&pair[0]), pair[1]);
        }
        assert_eq!(count_lit(frames.last().unwrap()), expected_lit);
    }
}
