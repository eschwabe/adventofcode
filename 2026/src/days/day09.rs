//! Day 9: Peaceful Parlor
//!
//! Track which sides of each tile are known to connect or known not to. Whatever all of a tile's
//! remaining shapes agree on is passed to its neighbours until nothing changes.
//!
//! This one-tile-at-a-time deduction is what the puzzle's examples use. Reasoning about the whole
//! board at once can pin down more traces, but then the larger example's total no longer matches.
//!
//! Part 2 adds one rule: a piece of trace can't connect to itself until it holds every trace. That
//! settles every tile without guessing, which the puzzle doesn't guarantee, so it is checked.

const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;
const ALL_SIDES: u8 = UP | RIGHT | DOWN | LEFT;

#[derive(Debug, PartialEq)]
struct Shape {
    symbol: char,
    sides: u8,
    print_time: usize,
}

impl Shape {
    const fn new(symbol: char, sides: u8, print_time: usize) -> Self {
        Self {
            symbol,
            sides,
            print_time,
        }
    }

    fn from_symbol(symbol: char) -> Option<&'static Shape> {
        SHAPES.iter().find(|shape| shape.symbol == symbol)
    }
}

static SHAPES: [Shape; 6] = [
    Shape::new('|', UP | DOWN, 2),
    Shape::new('-', LEFT | RIGHT, 3),
    Shape::new('F', DOWN | RIGHT, 5),
    Shape::new('7', DOWN | LEFT, 7),
    Shape::new('L', UP | RIGHT, 11),
    Shape::new('J', UP | LEFT, 13),
];

/// What is known about a tile: sides that must connect and sides that can't.
#[derive(Clone, Copy, PartialEq)]
struct Tile {
    connected: u8,
    blocked: u8,
}

impl Tile {
    const OBSTRUCTION: Tile = Tile {
        connected: 0,
        blocked: ALL_SIDES,
    };
    const DAMAGED: Tile = Tile {
        connected: 0,
        blocked: 0,
    };

    fn parse(symbol: char) -> Self {
        match symbol {
            '#' => Self::OBSTRUCTION,
            '.' => Self::DAMAGED,
            _ => {
                let shape =
                    Shape::from_symbol(symbol).unwrap_or_else(|| panic!("unknown tile {symbol:?}"));
                Self {
                    connected: shape.sides,
                    blocked: ALL_SIDES & !shape.sides,
                }
            }
        }
    }

    /// The trace's shape, once it is known. `None` for obstructions.
    fn shape(self) -> Option<&'static Shape> {
        SHAPES.iter().find(|shape| shape.sides == self.connected)
    }

    /// Adds every side that all still-possible shapes agree on.
    fn narrowed(self) -> Self {
        if self == Self::OBSTRUCTION {
            return self;
        }
        let (common, used) = SHAPES
            .iter()
            .map(|shape| shape.sides)
            .filter(|sides| sides & self.connected == self.connected && sides & self.blocked == 0)
            .fold((ALL_SIDES, 0), |(common, used), sides| {
                (common & sides, used | sides)
            });
        assert!(used != 0, "no trace shape fits a tile");
        Self {
            connected: common,
            blocked: ALL_SIDES & !used,
        }
    }
}

struct Board {
    width: usize,
    tiles: Vec<Tile>,
}

impl Board {
    fn parse(input: &str) -> Self {
        let width = input.lines().next().map_or(0, str::len);
        assert!(
            input.lines().all(|line| line.len() == width),
            "board rows differ in length"
        );
        let tiles = input
            .lines()
            .flat_map(str::chars)
            .map(Tile::parse)
            .collect();
        Self { width, tiles }
    }

    /// For each side of a tile: the side, the neighbour there (if on the board), and the
    /// neighbour's side that faces back.
    fn neighbours(&self, index: usize) -> [(u8, Option<usize>, u8); 4] {
        let column = index % self.width;
        let below = index + self.width;
        [
            (UP, index.checked_sub(self.width), DOWN),
            (RIGHT, (column + 1 < self.width).then_some(index + 1), LEFT),
            (DOWN, (below < self.tiles.len()).then_some(below), UP),
            (LEFT, (column > 0).then(|| index - 1), RIGHT),
        ]
    }

    /// Narrows tiles from what their neighbours show until nothing more can be learned.
    fn deduce(&mut self) {
        let mut pending: Vec<usize> = (0..self.tiles.len()).collect();
        while let Some(index) = pending.pop() {
            let before = self.tiles[index];
            let mut tile = before;
            for (side, neighbour, facing) in self.neighbours(index) {
                let other = neighbour.map_or(Tile::OBSTRUCTION, |n| self.tiles[n]);
                if other.connected & facing != 0 {
                    tile.connected |= side;
                }
                if other.blocked & facing != 0 {
                    tile.blocked |= side;
                }
            }
            assert!(
                tile.connected & tile.blocked == 0,
                "neighbouring tiles contradict each other"
            );
            tile = tile.narrowed();
            if tile != before {
                self.tiles[index] = tile;
                pending.extend(self.neighbours(index).iter().filter_map(|&(_, n, _)| n));
            }
        }
    }

    fn trace_count(&self) -> usize {
        self.tiles
            .iter()
            .filter(|&&tile| tile != Tile::OBSTRUCTION)
            .count()
    }

    /// Labels each tile with the piece of trace it belongs to, and gives each piece's size.
    fn label_pieces(&self) -> (Vec<usize>, Vec<usize>) {
        const UNLABELLED: usize = usize::MAX;
        let mut labels = vec![UNLABELLED; self.tiles.len()];
        let mut sizes = Vec::new();
        for start in 0..self.tiles.len() {
            if labels[start] != UNLABELLED {
                continue;
            }
            let label = sizes.len();
            let mut size = 0;
            let mut pending = vec![start];
            labels[start] = label;
            while let Some(index) = pending.pop() {
                size += 1;
                for (side, neighbour, _) in self.neighbours(index) {
                    let Some(next) = neighbour else { continue };
                    if self.tiles[index].connected & side != 0 && labels[next] == UNLABELLED {
                        labels[next] = label;
                        pending.push(next);
                    }
                }
            }
            sizes.push(size);
        }
        (labels, sizes)
    }

    /// Blocks every undecided side that would join a piece of trace to itself, unless that piece
    /// already holds every trace. Returns whether anything changed.
    fn block_early_loops(&mut self) -> bool {
        let trace_count = self.trace_count();
        let (labels, sizes) = self.label_pieces();
        let mut changed = false;
        for index in 0..self.tiles.len() {
            if sizes[labels[index]] == trace_count {
                continue;
            }
            for (side, neighbour, _) in self.neighbours(index) {
                let tile = &mut self.tiles[index];
                let undecided = (tile.connected | tile.blocked) & side == 0;
                if undecided && neighbour.is_some_and(|n| labels[n] == labels[index]) {
                    tile.blocked |= side;
                    changed = true;
                }
            }
        }
        changed
    }

    /// Deduces every trace, given that together they form a single closed loop.
    fn repair(&mut self) {
        self.deduce();
        while self.block_early_loops() {
            self.deduce();
        }
        let known = self.tiles.iter().filter(|t| t.shape().is_some()).count();
        assert_eq!(
            known,
            self.trace_count(),
            "some traces can't be deduced without guessing"
        );
        let (_, sizes) = self.label_pieces();
        assert!(sizes.contains(&known), "traces form more than one loop");
    }

    fn print_time(&self) -> usize {
        self.tiles
            .iter()
            .enumerate()
            .filter_map(|(index, tile)| {
                let (row, column) = (index / self.width, index % self.width);
                Some(tile.shape()?.print_time * (1 + row + 1000 * column))
            })
            .sum()
    }
}

pub fn part1(input: &str) -> Option<String> {
    let mut board = Board::parse(input);
    board.deduce();
    Some(board.print_time().to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let mut board = Board::parse(input);
    board.repair();
    Some(board.print_time().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn check_part1(file: &str, expected: &str) {
        let Some(input) = crate::example(file) else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some(expected));
    }

    #[track_caller]
    fn check_board(damaged: &str, repaired: &str, solve: fn(&mut Board)) {
        let (Some(damaged), Some(repaired)) = (crate::example(damaged), crate::example(repaired))
        else {
            return;
        };
        let mut board = Board::parse(&damaged);
        solve(&mut board);
        let shapes: Vec<_> = board.tiles.iter().map(|tile| tile.shape()).collect();
        let expected: Vec<_> = repaired
            .lines()
            .flat_map(str::chars)
            .map(Shape::from_symbol)
            .collect();
        assert_eq!(shapes, expected);
    }

    #[test]
    fn part1_small_example() {
        check_part1("9-test.txt", "290521");
    }

    #[test]
    fn part1_intact_example() {
        check_part1("9-2-test.txt", "50104");
    }

    #[test]
    fn part1_large_example() {
        check_part1("9-3-test.txt", "1853455");
    }

    #[test]
    fn deduces_small_example() {
        check_board("9-test.txt", "9-4-test.txt", Board::deduce);
    }

    #[test]
    fn deduces_large_example() {
        check_board("9-3-test.txt", "9-5-test.txt", Board::deduce);
    }

    #[track_caller]
    fn check_part2(file: &str, expected: &str) {
        let Some(input) = crate::example(file) else {
            return;
        };
        assert_eq!(part2(&input).as_deref(), Some(expected));
    }

    #[test]
    fn part2_small_example() {
        check_part2("9-test.txt", "662985");
    }

    #[test]
    fn part2_large_example() {
        check_part2("9-3-test.txt", "2663193");
    }

    #[test]
    fn repairs_small_example() {
        check_board("9-test.txt", "9-6-test.txt", Board::repair);
    }

    #[test]
    fn repairs_large_example() {
        check_board("9-3-test.txt", "9-7-test.txt", Board::repair);
    }
}
