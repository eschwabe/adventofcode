// Day 5: Cafeteria - Fresh Ingredient Checker
interface IngredientRange {
    start: number;
    end: number;
}

function day_5_parser(data: string): { ranges: IngredientRange[], ingredients: number[] } {
    const sections = data.split('\n\n');
    
    // Parse fresh ingredient ranges
    const ranges = sections[0].split('\n').map(line => {
        const [start, end] = line.split('-').map(Number);
        return { start, end };
    });
    
    // Parse available ingredient IDs
    const ingredients = sections[1].split('\n').map(Number);
    
    return { ranges, ingredients };
}

export function day_5_1(data: string): number {
    const { ranges, ingredients } = day_5_parser(data);
    
    let freshCount = 0;
    
    for (const id of ingredients) {
        // Check if this ingredient ID falls within any fresh range
        const isFresh = ranges.some(range => id >= range.start && id <= range.end);
        if (isFresh) {
            freshCount++;
        }
    }
    
    return freshCount;
}

export function day_5_2(data: string): number {
    const { ranges } = day_5_parser(data);
    
    // Sort ranges by start position
    const sortedRanges = [...ranges].sort((a, b) => a.start - b.start);
    
    // Merge overlapping ranges
    const mergedRanges: IngredientRange[] = [];
    let current = sortedRanges[0];
    
    for (let i = 1; i < sortedRanges.length; i++) {
        const next = sortedRanges[i];
        
        // Check if ranges overlap or are adjacent
        if (next.start <= current.end + 1) {
            // Merge by extending the end if needed
            current = {
                start: current.start,
                end: Math.max(current.end, next.end)
            };
        } else {
            // No overlap, save current and move to next
            mergedRanges.push(current);
            current = next;
        }
    }
    mergedRanges.push(current);
    
    // Count total IDs in merged ranges
    let totalIds = 0;
    for (const range of mergedRanges) {
        totalIds += range.end - range.start + 1;
    }
    
    return totalIds;
}
