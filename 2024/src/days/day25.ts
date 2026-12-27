function day_25_parser(data: string): [number[][],number[][]]  {
    const keys: number[][] = [];
    const locks: number[][] = [];
    
    const sections = data.split(/\n\s*\n/);

    for (const section of sections) {
        const lines = section.split('\n');
        if (lines[0].match(/^#+$/)) {
            const lock = Array(lines[0].length).fill(0);
            for (let i = 1; i < lines.length; i++) {
                for (let j = 0; j < lines[i].length; j++) {
                    if (lines[i][j] === '#') {
                        lock[j]++;
                    }
                }
            }
            locks.push(lock);
        }
        else {
            const key = Array(lines[0].length).fill(0);
            for (let i = 0; i < lines.length-1; i++) {
                for (let j = 0; j < lines[i].length; j++) {
                    if (lines[i][j] === '#') {
                        key[j]++;
                    }
                }
            }
            keys.push(key);
        }
    }

    return [keys, locks];
}

export function day_25_1(data: string): number {

    const maxPinDepth = 5;
    const [keys, locks] = day_25_parser(data);
    let keyLockFitCount = 0;

    for (const key of keys) {
        for (const lock of locks) {
            let fit = true;
            for (let i = 0; i < key.length; i++) {
                if (key[i] + lock[i] > maxPinDepth) {
                    fit = false;
                    break;
                }
            }
            if (fit) {
                keyLockFitCount++;
            }
        }
    }

    return keyLockFitCount;
}
