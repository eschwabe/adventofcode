function day_1_data_parser(data: string) {
    const list1: number[] = [];
    const list2: number[] = [];

    data.split('\n').forEach(line => {
        const numbers = line.split(/\s+/).map(Number);
        if (numbers.length > 0) {
            list1.push(numbers[0]);
            if (numbers.length > 1) {
                list2.push(numbers[1]);
            }
        }
    });

    return { list1, list2 };
}

export function day_1_1(data: string) {

    const { list1, list2 } = day_1_data_parser(data);

    list1.sort((a, b) => a - b);
    list2.sort((a, b) => a - b);

    let sum = 0;

    for (let i = 0; i < Math.min(list1.length, list2.length); i++) {
        sum += Math.abs(list1[i] - list2[i]);
    }

    return sum;
}

export function day_1_2(data: string) {
    const { list1, list2 } = day_1_data_parser(data);

    const counts = new Map<number, number>();
    for (const value of list2) {
        counts.set(value, (counts.get(value) ?? 0) + 1);
    }

    // a number that repeats in the left list counts each time
    let similarity = 0;
    for (const value of list1) {
        similarity += value * (counts.get(value) ?? 0);
    }

    return similarity;
}
