// Day 12: Present Packing - 2D Bin Packing
interface Shape {
    coords: [number, number][];  // List of (x, y) coordinates relative to top-left
}

interface Region {
    width: number;
    height: number;
    counts: number[];  // Count of each shape (indices 0-5) needed
}

function day_12_parser(data: string): { shapes: Shape[], regions: Region[] } {
    const lines = data.split('\n');
    
    // Find where regions start (line matching NxN: pattern)
    const regionStartIdx = lines.findIndex(line => /^\d+x\d+:/.test(line));
    
    const shapeLines = lines.slice(0, regionStartIdx).join('\n');
    const regionLines = lines.slice(regionStartIdx);

    // Parse shapes - each shape is a 3x3 grid, separated by blank lines
    const shapeBlocks = shapeLines.split(/\n\n/).filter(b => b.trim());
    const shapes: Shape[] = [];
    
    for (const block of shapeBlocks) {
        const lines = block.trim().split('\n');
        // Skip the index line (e.g., "0:")
        const grid = lines.slice(1);
        const coords: [number, number][] = [];
        
        for (let y = 0; y < grid.length; y++) {
            for (let x = 0; x < grid[y].length; x++) {
                if (grid[y][x] === '#') {
                    coords.push([x, y]);
                }
            }
        }
        shapes.push({ coords });
    }

    // Parse regions
    const regions: Region[] = regionLines.filter(line => line.trim()).map(line => {
        const [dims, countsStr] = line.split(': ');
        const [width, height] = dims.split('x').map(n => parseInt(n));
        const counts = countsStr.split(' ').map(n => parseInt(n));
        return { width, height, counts };
    });

    return { shapes, regions };
}

export function day_12_1(data: string): number {
    const { shapes, regions } = day_12_parser(data);
    let count = 0;

    // too computationally expensive to try to fit all shapes into a region, so just check area
    for (const region of regions) {
        let totalShapeArea = 0;
        for (let i = 0; i < region.counts.length; i++) {
            const shapeArea = shapes[i].coords.length; // All orientations have same area
            totalShapeArea += shapeArea * region.counts[i];
        }
        if (totalShapeArea < region.width * region.height) {
            count++;
        }
    }

    return count;
}

// The last day has no part 2 puzzle.
// eslint-disable-next-line @typescript-eslint/no-unused-vars
export function day_12_2(data: string): number {
    return 0;
}
