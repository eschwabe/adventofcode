// Day 2: Gift Shop - Invalid Product IDs
function day_2_parser(data: string): [number, number][] {
    const ranges = data.split(',').map(range => range.trim());
    return ranges.map(range => {
        const [start, end] = range.split('-').map(n => parseInt(n));
        return [start, end] as [number, number];
    });
}

function isInvalidId(id: number): boolean {
    const str = id.toString();
    const len = str.length;
    
    // Must be even length to be repeatable
    if (len % 2 !== 0) return false;
    
    const halfLen = len / 2;
    const firstHalf = str.substring(0, halfLen);
    const secondHalf = str.substring(halfLen);
    
    // Check if the two halves are identical
    return firstHalf === secondHalf;
}

function isInvalidIdPart2(id: number): boolean {
    const str = id.toString();
    const len = str.length;
    
    // Try all possible pattern lengths that divide evenly into the string length
    for (let patternLen = 1; patternLen <= len / 2; patternLen++) {
        if (len % patternLen !== 0) continue;
        
        const pattern = str.substring(0, patternLen);
        let isRepeated = true;
        
        // Check if the entire string is this pattern repeated
        for (let i = patternLen; i < len; i += patternLen) {
            if (str.substring(i, i + patternLen) !== pattern) {
                isRepeated = false;
                break;
            }
        }
        
        if (isRepeated) return true;
    }
    
    return false;
}

export function day_2_1(data: string): number {
    const ranges = day_2_parser(data);
    let sum = 0;
    
    for (const [start, end] of ranges) {
        for (let id = start; id <= end; id++) {
            if (isInvalidId(id)) {
                sum += id;
            }
        }
    }
    
    return sum;
}

export function day_2_2(data: string): number {
    const ranges = day_2_parser(data);
    let sum = 0;
    
    for (const [start, end] of ranges) {
        for (let id = start; id <= end; id++) {
            if (isInvalidIdPart2(id)) {
                sum += id;
            }
        }
    }
    
    return sum;
}
