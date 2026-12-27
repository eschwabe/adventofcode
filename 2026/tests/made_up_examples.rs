//! Made-up examples for each day, so that CI has something to check.
//!
//! The puzzles' own examples can't be committed, and tests that need them are skipped
//! where they are missing. Nothing here is copied from a puzzle, and the answers were
//! worked out by hand or with a separate brute-force program.

use advent::days::*;

/// Check both parts against the same input.
#[track_caller]
fn check(solve: [fn(&str) -> Option<String>; 2], input: &str, expected: [&str; 2]) {
    let answers = solve.map(|part| part(input));
    assert_eq!(answers.each_ref().map(Option::as_deref), expected.map(Some));
}

#[test]
fn day01_most_and_least_common() {
    let input = "5\n3\n5\n7\n2\n3\n5\n2\n5\n3\n";
    check([day01::part1, day01::part2], input, ["30", "42"]);
}

#[test]
fn day02_distances() {
    check([day02::part1, day02::part2], "gobbry\n", ["20", "31"]);
}

#[test]
fn day03_squares() {
    let input = "###..#\n\
                 ##.#.#\n\
                 ..###.\n\
                 .##.##\n\
                 #####.\n";
    check([day03::part1, day03::part2], input, ["5", "9"]);
}

#[test]
fn day04_barcodes() {
    // The lines need 2, 1, 3 and 3 instructions.
    let input = "rg?g\n?b?\nrgbr\ny??yb?y\n";
    check([day04::part1, day04::part2], input, ["9", "18"]);
}

#[test]
fn day05_buttons() {
    let input = "[4] [*3] [2->19] [/5] [oct] [bksp]\n";
    check([day05::part1, day05::part2], input, ["994", "25877503"]);
}

/// Light IDs on a square grid of the given side, as the puzzle lists their wires.
fn wires(side: usize, id: impl Fn(usize, usize) -> usize) -> String {
    let mut input = String::new();
    for y in 0..side {
        for x in 0..side {
            let right = (x + 1 < side).then(|| id(x + 1, y));
            let below = (y + 1 < side).then(|| id(x, y + 1));
            let neighbours: Vec<String> = [right, below]
                .into_iter()
                .flatten()
                .map(|n| n.to_string())
                .collect();
            if !neighbours.is_empty() {
                input += &format!("{}-{}\n", id(x, y), neighbours.join(","));
            }
        }
    }
    input
}

#[test]
fn day06_middle_light() {
    let input = wires(5, |x, y| 100 + 5 * y + x);
    assert_eq!(day06::part1(&input).as_deref(), Some("112"));
}

#[test]
fn day06_light_position() {
    // The first three positions are the ones part 2 gives; the last is the answer.
    let known = [(47, 30), (29, 59), (56, 35), (12, 41)];
    let input = wires(61, |x, y| match known.iter().position(|&p| p == (x, y)) {
        Some(3) => 2026,
        Some(index) => index + 1,
        None => 10_000 + 61 * y + x,
    });
    assert_eq!(day06::part2(&input).as_deref(), Some("12,41"));
}

#[test]
fn day07_locations() {
    let input = "A is at 3,4\n\
                 B is +2,-1 from A\n\
                 SHOVEL is between B and C\n\
                 C is at 9,7\n\
                 X is +5,+5 from SHOVEL\n";
    check([day07::part1, day07::part2], input, ["7,5", "12,10"]);
}

#[test]
fn day08_password() {
    let input = "Seed: wordy\nPassword start: 2000\nPassword length: 10\n";
    check(
        [day08::part1, day08::part2],
        input,
        ["rrwydyorwy", "yorwwrrdyo"],
    );
}

#[test]
fn day09_ring_around_obstructions() {
    // Every tile has only two open sides, so both parts find the same loop.
    let input = "....\n.##.\n....\n";
    check([day09::part1, day09::part2], input, ["84116", "84116"]);
}

#[test]
fn day09_single_loop() {
    // The middle columns could also close into two loops, which part 2 rules out.
    let input = "....\n..-.\n..-.\n...J\n";
    assert_eq!(day09::part2(input).as_deref(), Some("166253"));
}

/// Two robots, each in its own corridor.
const TWO_CORRIDORS: &str = "######\n\
                             #@..S#\n\
                             ######\n\
                             #S.@.#\n\
                             #.##.#\n\
                             ######\n";

#[test]
fn day10_instructions() {
    let shared_cave = "#########\n\
                       #@..#S..#\n\
                       #.#.#.#.#\n\
                       #..S#..@#\n\
                       #########\n";
    // 8 for the first region and 5 for the second.
    let input = format!("{shared_cave}\n{TWO_CORRIDORS}");
    assert_eq!(day10::part1(&input).as_deref(), Some("40"));
}

#[test]
fn day10_broadcasts() {
    // 7 for the first region and 2 for the second.
    let input = format!("{TWO_CORRIDORS}\n#####\n#@.S#\n#####\n");
    assert_eq!(day10::part2(&input).as_deref(), Some("14"));
}

#[test]
fn day11_program() {
    // 1600, 2100 and 3900 all end at 2026.
    let input = "acc = acc + 500 if acc < 1700\n\
                 acc = 6000 - acc if acc > 3500\n\
                 acc = acc + -90\n\
                 acc = 4000 - acc if acc < 1900\n\
                 acc = acc + 16 if acc > 2000\n";
    check([day11::part1, day11::part2], input, ["1936", "3"]);
}

#[test]
fn day12_straight_corridor() {
    // T is a crossing and X a room whose doors lead nowhere, so the way through is a straight
    // line across a map that is 3^10 tiles wide.
    let input = "Room \"T\":\n\
                 XTX\n\
                 TTT\n\
                 XTX\n\
                 #.#\n\
                 ...\n\
                 #.#\n\
                 \n\
                 Room \"X\":\n\
                 XXX\n\
                 XXX\n\
                 XXX\n\
                 #.#\n\
                 .#.\n\
                 #.#\n";
    assert_eq!(day12::part1(input).as_deref(), Some("59048"));
}
