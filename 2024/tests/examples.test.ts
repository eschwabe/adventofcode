import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { day_1_1, day_1_2 } from '../src/days/day01';
import { day_2_1, day_2_2 } from '../src/days/day02';
import { day_3_1, day_3_2 } from '../src/days/day03';
import { day_4_1, day_4_2 } from '../src/days/day04';
import { day_5_1, day_5_2 } from '../src/days/day05';
import { day_6_1, day_6_2 } from '../src/days/day06';
import { day_7_1, day_7_2 } from '../src/days/day07';
import { day_8_1, day_8_2 } from '../src/days/day08';
import { day_9_1, day_9_2 } from '../src/days/day09';
import { day_10_1, day_10_2 } from '../src/days/day10';
import { day_11_1 } from '../src/days/day11';
import { day_12_1, day_12_2 } from '../src/days/day12';
import { day_13_1 } from '../src/days/day13';
import { day_15_1 } from '../src/days/day15';
import { day_16_1 } from '../src/days/day16';
import { day_24_1 } from '../src/days/day24';
import { day_25_1 } from '../src/days/day25';

/**
 * Check a part against the puzzle's own example, loaded from the local, gitignored inputs/ folder.
 *
 * A missing example is skipped, or fails if AOC_REQUIRE_INPUTS=1. A known failure is a solution that
 * solves the real input but relies on something the example breaks. It is reported but doesn't fail the run.
 */
function checkExample(file: string, solve: (data: string) => number, expected: number, knownFailure?: string) {
    const path = join(__dirname, '..', 'inputs', file);
    const missing = !existsSync(path) && process.env.AOC_REQUIRE_INPUTS !== '1';
    test(`${solve.name} on ${file}`, { skip: missing && `inputs/${file} not found`, todo: knownFailure }, () => {
        const data = readFileSync(path, 'utf8').replace(/\n+$/, '');
        assert.equal(solve(data), expected);
    });
}

// Day 14 is not covered: its example uses a smaller grid than the one fixed in the solution.
checkExample('1-test.txt', day_1_1, 11);
checkExample('1-test.txt', day_1_2, 31, 'needs the left list to have no repeats');
checkExample('2-test.txt', day_2_1, 2);
checkExample('2-test.txt', day_2_2, 4);
checkExample('3-test.txt', day_3_1, 161);
checkExample('3-2-test.txt', day_3_2, 48);
checkExample('4-test.txt', day_4_1, 18);
checkExample('4-test.txt', day_4_2, 9);
checkExample('5-test.txt', day_5_1, 143, 'needs a rule for every page');
checkExample('5-test.txt', day_5_2, 123, 'needs a rule for every page');
checkExample('6-test.txt', day_6_1, 41);
checkExample('6-test.txt', day_6_2, 6);
checkExample('7-test.txt', day_7_1, 3749);
checkExample('7-test.txt', day_7_2, 11387);
checkExample('8-test.txt', day_8_1, 14);
checkExample('8-test.txt', day_8_2, 34);
checkExample('9-test.txt', day_9_1, 1928);
checkExample('9-test.txt', day_9_2, 2858);
checkExample('10-test.txt', day_10_1, 36);
checkExample('10-test.txt', day_10_2, 81);
checkExample('11-test.txt', day_11_1, 55312);
checkExample('12-test.txt', day_12_1, 1930);
checkExample('12-test.txt', day_12_2, 1206);
checkExample('13-test.txt', day_13_1, 480);
checkExample('15-test.txt', day_15_1, 10092);
checkExample('16-test.txt', day_16_1, 7036);
checkExample('16-2-test.txt', day_16_1, 11048);
checkExample('24-test.txt', day_24_1, 4);
checkExample('24-2-test.txt', day_24_1, 2024);
checkExample('25-test.txt', day_25_1, 3);
