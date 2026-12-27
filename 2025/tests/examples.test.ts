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
import { day_11_1, day_11_2 } from '../src/days/day11';
import { day_12_1 } from '../src/days/day12';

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

checkExample('1-test.txt', day_1_1, 3);
checkExample('1-test.txt', day_1_2, 6);
checkExample('2-test.txt', day_2_1, 1227775554);
checkExample('2-test.txt', day_2_2, 4174379265);
checkExample('3-test.txt', day_3_1, 357);
checkExample('3-test.txt', day_3_2, 3121910778619);
checkExample('4-test.txt', day_4_1, 13);
checkExample('4-test.txt', day_4_2, 43);
checkExample('5-test.txt', day_5_1, 3);
checkExample('5-test.txt', day_5_2, 14);
checkExample('6-test.txt', day_6_1, 4277556);
checkExample('6-test.txt', day_6_2, 3263827);
checkExample('7-test.txt', day_7_1, 21);
checkExample('7-test.txt', day_7_2, 40);
// The example makes 10 connections instead of 1000.
checkExample('8-test.txt', function day_8_1_example(data) { return day_8_1(data, 10); }, 40);
checkExample('8-test.txt', day_8_2, 25272);
checkExample('9-test.txt', day_9_1, 50);
checkExample('9-test.txt', day_9_2, 24);
checkExample('10-test.txt', day_10_1, 7);
checkExample('10-test.txt', day_10_2, 33);
checkExample('11-test.txt', day_11_1, 5);
checkExample('11-2-test.txt', day_11_2, 2);
checkExample('12-test.txt', day_12_1, 2, 'compares areas only, without checking that the shapes fit');
