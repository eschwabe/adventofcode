import * as fs from 'fs';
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
import { day_13_1 } from './src/days/day13';
import { day_14_1, day_14_2 } from './src/days/day14';
import { day_15_1 } from './src/days/day15';
import { day_16_1 } from './src/days/day16';
import { day_24_1 } from './src/days/day24';
import { day_25_1 } from './src/days/day25';

function main() {

    const functionMap = {
        '1.1': day_1_1,
        '1.2': day_1_2,
        '2.1': day_2_1,
        '2.2': day_2_2,
        '3.1': day_3_1,
        '3.2': day_3_2,
        '4.1': day_4_1,
        '4.2': day_4_2,
        '5.1': day_5_1,
        '5.2': day_5_2,
        '6.1': day_6_1,
        '6.2': day_6_2,
        '7.1': day_7_1,
        '7.2': day_7_2,
        '8.1': day_8_1,
        '8.2': day_8_2,
        '9.1': day_9_1,
        '9.2': day_9_2,
        '10.1': day_10_1,
        '10.2': day_10_2,
        '11.1': day_11_1,
        '11.2': day_11_2,
        '12.1': day_12_1,
        '12.2': day_12_2,
        '13.1': day_13_1,
        '14.1': day_14_1,
        '14.2': day_14_2,
        '15.1': day_15_1,
        '16.1': day_16_1,
        '24.1': day_24_1,
        '25.1': day_25_1,
    };

    function parseArguments() {
        const args = process.argv.slice(2);
        if (args.length < 2) {
            throw new Error("Please provide a filename and a function selector.");
        }
        return {
            filename: args[0],
            functionSelector: args[1]
        };
    }

    const { filename, functionSelector } = parseArguments();

    fs.readFile(filename, 'utf8', (err, data) => {
        if (err) {
            console.error("Error reading file:", err);
            return;
        }

        if (!functionMap[functionSelector as keyof typeof functionMap]) {
            console.error("Unknown function selector:", functionSelector);
            return;
        }

        const result = functionMap[functionSelector as keyof typeof functionMap](data);

        console.log("Day " + functionSelector + ": " + result);
    });

}

main();