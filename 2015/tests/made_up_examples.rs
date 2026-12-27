//! Made-up examples, so that CI has something to check. Days 7 and 16 have theirs in
//! their own files.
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
fn day01_floors() {
    check([day01::part1, day01::part2], "(()))(((\n", ["2", "5"]);
    assert_eq!(day01::part2("()("), None);
}

#[test]
fn day02_boxes() {
    // 24 + 150 of paper, 12 + 118 of ribbon.
    check(
        [day02::part1, day02::part2],
        "3x1x2\n5x5x4\n",
        ["174", "130"],
    );
}

#[test]
fn day03_houses() {
    check([day03::part1, day03::part2], ">>v<^\n", ["5", "3"]);
}

#[test]
fn day04_hash_with_five_zeroes() {
    assert_eq!(day04::part1("reindeer\n").as_deref(), Some("3509546"));
}

#[test]
fn day05_nice_strings() {
    // Part 1 rejects a forbidden pair, too few vowels and no double letter, in that order.
    let part1 = "balloon\neerie\nabbeei\nletter\naudio\n";
    assert_eq!(day05::part1(part1).as_deref(), Some("2"));
    // Part 2 rejects a pair that only overlaps itself, then one with no letter to sandwich.
    let part2 = "cocoa\nbanana\nzooom\ntartar\n";
    assert_eq!(day05::part2(part2).as_deref(), Some("2"));
}

#[test]
fn day06_lights() {
    let input = "turn on 1,1 through 3,3\n\
                 toggle 3,3 through 4,5\n\
                 turn off 0,1 through 1,9\n";
    check([day06::part1, day06::part2], input, ["10", "18"]);
}

#[test]
fn day08_string_literals() {
    let input = r#""a\\b"
"\x41\""
"plain"
"#;
    check([day08::part1, day08::part2], input, ["11", "17"]);
}

#[test]
fn day09_routes() {
    let input = "Lima to Oslo = 90\n\
                 Lima to Cairo = 35\n\
                 Lima to Quito = 12\n\
                 Oslo to Cairo = 48\n\
                 Oslo to Quito = 77\n\
                 Cairo to Quito = 60\n";
    check([day09::part1, day09::part2], input, ["95", "227"]);
}

#[test]
fn day10_look_and_say() {
    check([day10::part1, day10::part2], "7\n", ["95798", "1355550"]);
    // The only sequence that describes itself.
    check([day10::part1, day10::part2], "22\n", ["2", "2"]);
}

#[test]
fn day11_next_passwords() {
    check(
        [day11::part1, day11::part2],
        "bbbbbbzz\n",
        ["bbbbbcdd", "bbbbccde"],
    );
}

#[test]
fn day12_json_numbers() {
    // Only a property value of exactly "red" rules an object out.
    let input = r#"{"a":[1,-5,{"b":"red","c":7}],"d":{"e":["red",10]},"f":"red-ish"}"#;
    check([day12::part1, day12::part2], input, ["13", "6"]);
}

#[test]
fn day13_seating() {
    let input = "Ada would gain 10 happiness units by sitting next to Bo.\n\
                 Ada would lose 30 happiness units by sitting next to Cy.\n\
                 Ada would gain 25 happiness units by sitting next to Di.\n\
                 Bo would lose 5 happiness units by sitting next to Ada.\n\
                 Bo would gain 40 happiness units by sitting next to Cy.\n\
                 Bo would lose 12 happiness units by sitting next to Di.\n\
                 Cy would gain 8 happiness units by sitting next to Ada.\n\
                 Cy would gain 15 happiness units by sitting next to Bo.\n\
                 Cy would lose 20 happiness units by sitting next to Di.\n\
                 Di would gain 33 happiness units by sitting next to Ada.\n\
                 Di would lose 7 happiness units by sitting next to Bo.\n\
                 Di would gain 50 happiness units by sitting next to Cy.\n";
    check([day13::part1, day13::part2], input, ["148", "143"]);
}

#[test]
fn day14_race() {
    let input = "Ada can fly 20 km/s for 7 seconds, but then must rest for 60 seconds.\n\
                 Bo can fly 9 km/s for 15 seconds, but then must rest for 58 seconds.\n\
                 Cy can fly 25 km/s for 4 seconds, but then must rest for 41 seconds.\n";
    check([day14::part1, day14::part2], input, ["5600", "2336"]);
}

#[test]
fn day15_cookies() {
    let input = "Oats: capacity 5, durability -1, flavor 0, texture 2, calories 6\n\
                 Honey: capacity -2, durability 4, flavor 1, texture 0, calories 3\n\
                 Nuts: capacity 0, durability 0, flavor 3, texture -1, calories 8\n";
    check(
        [day15::part1, day15::part2],
        input,
        ["120046080", "117810000"],
    );
}

#[test]
fn day17_containers() {
    let input = "100\n50\n50\n75\n75\n25\n125\n30\n20\n";
    check([day17::part1, day17::part2], input, ["12", "4"]);
}

#[test]
fn day18_lights() {
    let input = ".#..#.\n\
                 ....#.\n\
                 ...#..\n\
                 #.###.\n\
                 ...###\n\
                 ###.#.\n";
    check([day18::part1, day18::part2], input, ["8", "16"]);
}

#[test]
fn day19_molecules() {
    // Doubling either A gives the same molecule, so only four results are distinct.
    let one_step = "A => AA\nA => B\nB => A\n\nAAB\n";
    assert_eq!(day19::part1(one_step).as_deref(), Some("4"));

    // e, AB, CAB, CCAB, CCABC
    let from_scratch = "e => AB\nA => CA\nB => BC\n\nCCABC\n";
    assert_eq!(day19::part2(from_scratch).as_deref(), Some("4"));
}

#[test]
fn day20_presents() {
    // House 20 gets 10 * 42 presents. At 11 each, house 18 already has 11 * 39.
    check([day20::part1, day20::part2], "420\n", ["20", "18"]);
}

#[test]
fn day21_shopping() {
    let input = "Hit Points: 80\nDamage: 11\nArmor: 1\n";
    check([day21::part1, day21::part2], input, ["90", "188"]);
}

#[test]
fn day22_spells() {
    let input = "Hit Points: 44\nDamage: 9\n";
    check([day22::part1, day22::part2], input, ["734", "794"]);
}

#[test]
fn day23_program() {
    // Part 2 starts with a = 1, which skips the first jump and so one more increment of b.
    let input = "jio a, +2\n\
                 jmp +2\n\
                 inc b\n\
                 inc b\n\
                 jie b, +2\n\
                 tpl b\n\
                 inc b\n\
                 hlf b\n";
    check([day23::part1, day23::part2], input, ["2", "1"]);
}

#[test]
fn day24_packages() {
    let input = "1\n2\n3\n5\n6\n8\n9\n12\n14\n";
    check([day24::part1, day24::part2], input, ["84", "14"]);
}

#[test]
fn day25_code() {
    assert_eq!(
        day25::part1("row 10, column 7\n").as_deref(),
        Some("11950267")
    );
}
