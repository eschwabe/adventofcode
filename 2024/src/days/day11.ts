function day_11_apply_rules_recurse(stone: string, remainingBlinks: number, cache: Map<string, number>): number {

    // check cache if stone has been previously computed
    const cacheKey = `${stone}-${remainingBlinks}`;
    if (cache.has(cacheKey)) {
        return cache.get(cacheKey)!;
    }

    if (remainingBlinks === 0) {
        return 1;
    }

    let totalStones: number;
    if (stone === '0') {
        totalStones = day_11_apply_rules_recurse('1', remainingBlinks - 1, cache);
    }
    else if (stone.length % 2 === 0) {
        totalStones = day_11_apply_rules_recurse(stone.slice(0, stone.length / 2), remainingBlinks - 1, cache) +
            day_11_apply_rules_recurse(Number.parseInt(stone.slice(stone.length / 2)).toString(), remainingBlinks - 1, cache);
    }
    else {
        totalStones = day_11_apply_rules_recurse((Number.parseInt(stone) * 2024).toString(), remainingBlinks - 1, cache);
    }

    cache.set(cacheKey, totalStones);

    return totalStones;
}

function day_11_blinks(data: string, blinks: number): number {
    const stones = data.split(' ');
    const cache = new Map<string, number>();
    let stoneCount = 0;

    for (const stone of stones) {
        stoneCount += day_11_apply_rules_recurse(stone, blinks, cache);
    }

    return stoneCount;
}

export function day_11_2(data: string): number {
    return day_11_blinks(data, 75);
}

export function day_11_1(data: string): number {
    return day_11_blinks(data, 25);
}
