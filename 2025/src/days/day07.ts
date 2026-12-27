// Day 7: Laboratories - Tachyon Manifold
function day_7_parser(data: string): string[] {
    return data.split('\n');
}

export function day_7_1(data: string): number {
    const grid = day_7_parser(data);
    const rows = grid.length;
    const cols = grid[0].length;
    
    // Find starting position (S)
    let startCol = -1;
    for (let col = 0; col < cols; col++) {
        if (grid[0][col] === 'S') {
            startCol = col;
            break;
        }
    }
    
    if (startCol === -1) {
        throw new Error("Could not find starting position 'S'");
    }
    
    let splitCount = 0;
    
    // Use a set to track active beam columns at each row
    // Start with one beam at the starting column, row 1 (below S)
    let activeBeams = new Set<number>();
    activeBeams.add(startCol);
    
    // Process row by row starting from row 1
    for (let row = 1; row < rows && activeBeams.size > 0; row++) {
        const newBeams = new Set<number>();
        
        for (const col of activeBeams) {
            const cell = grid[row][col];
            
            if (cell === '^') {
                // Beam hits a splitter - count the split and create two new beams
                splitCount++;
                // Left beam (if in bounds)
                if (col - 1 >= 0) {
                    newBeams.add(col - 1);
                }
                // Right beam (if in bounds)
                if (col + 1 < cols) {
                    newBeams.add(col + 1);
                }
            } else if (cell === '.') {
                // Beam passes through empty space
                newBeams.add(col);
            }
            // If cell is something else (including S), beam stops
        }
        
        activeBeams = newBeams;
    }
    
    return splitCount;
}

export function day_7_2(data: string): number {
    const grid = day_7_parser(data);
    const rows = grid.length;
    const cols = grid[0].length;
    
    // Find starting position (S)
    let startCol = -1;
    for (let col = 0; col < cols; col++) {
        if (grid[0][col] === 'S') {
            startCol = col;
            break;
        }
    }
    
    if (startCol === -1) {
        throw new Error("Could not find starting position 'S'");
    }
    
    // Track number of timelines at each column position
    // Key: column, Value: number of timelines at that position
    let timelineCounts = new Map<number, number>();
    timelineCounts.set(startCol, 1);
    
    // Process row by row starting from row 1
    for (let row = 1; row < rows && timelineCounts.size > 0; row++) {
        const newCounts = new Map<number, number>();
        
        for (const [col, count] of timelineCounts) {
            const cell = grid[row][col];
            
            if (cell === '^') {
                // Beam hits a splitter - each timeline splits into two
                // Left beam (if in bounds)
                if (col - 1 >= 0) {
                    newCounts.set(col - 1, (newCounts.get(col - 1) || 0) + count);
                }
                // Right beam (if in bounds)
                if (col + 1 < cols) {
                    newCounts.set(col + 1, (newCounts.get(col + 1) || 0) + count);
                }
            } else if (cell === '.') {
                // Beam passes through empty space - timelines continue
                newCounts.set(col, (newCounts.get(col) || 0) + count);
            }
            // If cell is something else, beam stops (timelines end)
        }
        
        timelineCounts = newCounts;
    }
    
    // Sum all remaining timelines
    let totalTimelines = 0;
    for (const count of timelineCounts.values()) {
        totalTimelines += count;
    }
    
    return totalTimelines;
}
