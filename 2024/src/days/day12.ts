function day_12_find_area_perimeter(plot: string[][], row: number, col: number, visited: Set<string>, bulk: boolean) : [number, number] {

    const directions = [
        [-1, 0], // up      -- perimeter left/right
        [0, 1],  // right   -- perimeter up/down
        [1, 0],  // down    -- perimeter left/right
        [0, -1]  // left    -- perimeter up/down
    ];

    let area = 0;
    let perimeter = 0;
    let bulkPerimeter = 0;
    const perimeterLocations = new Set<string>();

    function validPosition(row: number, col: number): boolean {
        return row >= 0 && row < plot.length && col >= 0 && col < plot[row].length;
    }

    function dfs(regionType: string, row: number, col: number) {
        if (!validPosition(row, col) || plot[row][col] != regionType || visited.has(`${row},${col}`)) {
            return;
        }

        visited.add(`${row},${col}`);
        area++;

        for (let i = 0; i < directions.length; i++) {
            const [dRow, dCol] = directions[i];
            const newRow = row + dRow;
            const newCol = col + dCol;
            if (!validPosition(newRow, newCol) || plot[newRow][newCol] != regionType) {
                perimeterLocations.add(`${row},${col},${i}`);
                perimeter++;
            }
            else {
                dfs(regionType, newRow, newCol);
            }
        }
    }

    dfs(plot[row][col], row, col);

    // brute force bulk perimeter calculation
    if (bulk) {
        const perimeterVisited = new Set<string>();
        for (let row = 0; row < plot.length; row++) {
            for (let col = 0; col < plot[row].length; col++) {
                for (let i = 0; i < directions.length; i++) {
                    if (perimeterLocations.has(`${row},${col},${i}`)) {
                        if ((i == 0 || i == 2) && (!perimeterVisited.has(`${row},${col-1},${i}`) && !perimeterVisited.has(`${row},${col+1},${i}`)) ||
                            (i == 1 || i == 3) && (!perimeterVisited.has(`${row-1},${col},${i}`) && !perimeterVisited.has(`${row+1},${col},${i}`))) {
                                bulkPerimeter++;
                        }
                        perimeterVisited.add(`${row},${col},${i}`);
                    }
                }
            }
        }
        return [area, bulkPerimeter];
    }

    return [area, perimeter];
}

function day_12_find_regions(data: string, bulk: boolean): number {
    const plot = data.split('\n').map(group => group.split(''));
    const visited = new Set<string>();
    let fenceCost = 0;

    for (let row = 0; row < plot.length; row++) {
        for (let col = 0; col < plot[row].length; col++) {
            const [area, perimeter] = day_12_find_area_perimeter(plot, row, col, visited, bulk);
            fenceCost += area * perimeter;
            if (area > 0 || perimeter > 0) {
                console.log(`${plot[row][col]}: area=${area}, perimeter=${perimeter}`);
            }
        }
    }

    return fenceCost;
}

export function day_12_2(data: string): number {
    return day_12_find_regions(data, true);
}

export function day_12_1(data: string): number {
    return day_12_find_regions(data, false);
}
