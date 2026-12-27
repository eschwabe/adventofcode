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

// All distinct rotations and flips of a shape. Each one lists its cells in reading order, relative to the first.
function day_12_orientations(shape: Shape): [number, number][][] {
    const orientations = new Map<string, [number, number][]>();
    let coords = shape.coords;
    for (let i = 0; i < 8; i++) {
        coords = coords.map(([x, y]) => [-y, x]); // rotate
        if (i === 4) {
            coords = coords.map(([x, y]) => [-x, y]); // flip
        }
        const sorted = [...coords].sort((a, b) => a[1] - b[1] || a[0] - b[0]);
        const [firstX, firstY] = sorted[0];
        const relative = sorted.map(([x, y]): [number, number] => [x - firstX, y - firstY]);
        orientations.set(JSON.stringify(relative), relative);
    }
    return [...orientations.values()];
}

// Exact search. Goes through the cells in reading order, and either starts a shape at each free cell or leaves it empty.
function day_12_can_pack(region: Region, orientations: [number, number][][][], emptyCells: number): boolean {
    const { width, height } = region;
    const counts = [...region.counts];
    const used: boolean[] = new Array(width * height).fill(false);
    const failed = new Set<string>();

    function search(cell: number, empty: number): boolean {
        if (counts.every(count => count === 0)) return true;
        while (used[cell]) cell++;
        if (cell >= used.length) return false;

        // Shapes are 3 rows high, so later rows are still untouched
        const window = used.slice(cell, cell + 3 * width).map(Number).join('');
        const key = `${cell},${counts},${window}`;
        if (failed.has(key)) return false;

        const x0 = cell % width;
        const y0 = Math.floor(cell / width);
        for (let shape = 0; shape < counts.length; shape++) {
            if (counts[shape] === 0) continue;
            for (const coords of orientations[shape]) {
                const fits = coords.every(([dx, dy]) => {
                    const x = x0 + dx;
                    const y = y0 + dy;
                    return x >= 0 && x < width && y < height && !used[y * width + x];
                });
                if (!fits) continue;

                const cells = coords.map(([dx, dy]) => cell + dy * width + dx);
                for (const c of cells) used[c] = true;
                counts[shape]--;
                const packed = search(cell + 1, empty);
                counts[shape]++;
                for (const c of cells) used[c] = false;
                if (packed) return true;
            }
        }

        if (empty > 0 && search(cell + 1, empty - 1)) return true;
        failed.add(key);
        return false;
    }

    return search(0, emptyCells);
}

export function day_12_1(data: string): number {
    const { shapes, regions } = day_12_parser(data);
    const orientations = shapes.map(day_12_orientations);
    let count = 0;

    for (const region of regions) {
        let totalShapeArea = 0;
        let totalShapes = 0;
        for (let i = 0; i < region.counts.length; i++) {
            const shapeArea = shapes[i].coords.length; // All orientations have same area
            totalShapeArea += shapeArea * region.counts[i];
            totalShapes += region.counts[i];
        }

        // The real input is settled by the two quick checks, so the slow search only runs on small regions
        const emptyCells = region.width * region.height - totalShapeArea;
        if (emptyCells < 0) continue;
        const separateSquares = Math.floor(region.width / 3) * Math.floor(region.height / 3);
        if (totalShapes <= separateSquares || day_12_can_pack(region, orientations, emptyCells)) {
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
