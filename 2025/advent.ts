import * as fs from 'fs';
import { exit } from 'process';
import { day_1_1, day_1_2 } from './src/days/day01';
import { day_2_1, day_2_2 } from './src/days/day02';
import { day_3_1, day_3_2 } from './src/days/day03';
import { day_4_1, day_4_2 } from './src/days/day04';
import { day_5_1, day_5_2 } from './src/days/day05';
import { day_6_1, day_6_2 } from './src/days/day06';
import { day_7_1, day_7_2 } from './src/days/day07';
import { day_8_1, day_8_2 } from './src/days/day08';
import { day_9_1, day_9_2 } from './src/days/day09';
import { day_10_1, day_10_2 } from './src/days/day10';
import { day_11_1, day_11_2 } from './src/days/day11';
import { day_12_1, day_12_2 } from './src/days/day12';

// Main runner
const args = process.argv.slice(2);
if (args.length < 2) {
    console.log('Usage: ts-node advent.ts <day> <part> [input_file]');
    exit(1);
}

const day = parseInt(args[0]);
const part = parseInt(args[1]);
const inputFile = args[2] || `inputs/${day}.txt`;

try {
    const data = fs.readFileSync(inputFile, 'utf8').trim();
    let result: number;

    switch (day) {
        case 1:
            result = part === 1 ? day_1_1(data) : day_1_2(data);
            break;
        case 2:
            result = part === 1 ? day_2_1(data) : day_2_2(data);
            break;
        case 3:
            result = part === 1 ? day_3_1(data) : day_3_2(data);
            break;
        case 4:
            result = part === 1 ? day_4_1(data) : day_4_2(data);
            break;
        case 5:
            result = part === 1 ? day_5_1(data) : day_5_2(data);
            break;
        case 6:
            result = part === 1 ? day_6_1(data) : day_6_2(data);
            break;
        case 7:
            result = part === 1 ? day_7_1(data) : day_7_2(data);
            break;
        case 8:
            result = part === 1 ? day_8_1(data) : day_8_2(data);
            break;
        case 9:
            result = part === 1 ? day_9_1(data) : day_9_2(data);
            break;
        case 10:
            result = part === 1 ? day_10_1(data) : day_10_2(data);
            break;
        case 11:
            result = part === 1 ? day_11_1(data) : day_11_2(data);
            break;
        case 12:
            result = part === 1 ? day_12_1(data) : day_12_2(data);
            break;
        // Add more days here as needed
        default:
            console.log(`Day ${day} not implemented yet`);
            exit(1);
    }

    console.log(`Day ${day} Part ${part}: ${result}`);
} catch (error) {
    console.error(`Error: ${error}`);
    exit(1);
}
