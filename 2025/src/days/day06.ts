// Day 6: Trash Compactor - Vertical Math Problems
function day_6_parser(data: string): { numbers: number[][], operators: string[] } {
    const lines = data.split('\n');
    
    // Last line is operators, all lines before are numbers
    const numberLines = lines.slice(0, -1);
    const operatorLine = lines[lines.length - 1];
    
    // Split each line by multiple spaces to get columns
    const numberColumns: string[][] = [];
    
    for (const line of numberLines) {
        // Split by one or more spaces, filtering out empty strings
        const tokens = line.split(/\s+/).filter(s => s.length > 0);
        for (let i = 0; i < tokens.length; i++) {
            if (!numberColumns[i]) {
                numberColumns[i] = [];
            }
            numberColumns[i].push(tokens[i]);
        }
    }
    
    // Split operator line the same way
    const operatorTokens = operatorLine.split(/\s+/).filter(s => s.length > 0);
    
    // Build problems
    const problems: number[][] = [];
    const operators: string[] = [];
    
    for (let i = 0; i < operatorTokens.length; i++) {
        if (i < numberColumns.length) {
            const column = numberColumns[i];
            const nums = column.map(s => parseInt(s));
            if (nums.every(n => !isNaN(n)) && nums.length === numberLines.length) {
                problems.push(nums);
                operators.push(operatorTokens[i]);
            }
        }
    }
    
    return { numbers: problems, operators };
}

export function day_6_1(data: string): number {
    const { numbers, operators } = day_6_parser(data);
    
    let grandTotal = 0;
    
    // Solve each problem
    for (let i = 0; i < numbers.length; i++) {
        const problemNumbers = numbers[i];
        const operator = operators[i];
        
        let result: number;
        if (operator === '+') {
            result = problemNumbers.reduce((sum, n) => sum + n, 0);
        } else if (operator === '*') {
            result = problemNumbers.reduce((product, n) => product * n, 1);
        } else {
            throw new Error(`Unknown operator: ${operator}`);
        }
        
        grandTotal += result;
    }
    
    return grandTotal;
}

export function day_6_2(data: string): number {
    const lines = data.split('\n');
    
    // Last line is operators, all lines before are numbers/digits
    const numberLines = lines.slice(0, -1);
    const operatorLine = lines[lines.length - 1];
    
    // Pad all lines to the same length
    const maxLen = Math.max(...lines.map(l => l.length));
    const paddedNumberLines = numberLines.map(l => l.padEnd(maxLen));
    const paddedOperatorLine = operatorLine.padEnd(maxLen);
    
    // A column is a "separator" if ALL characters in that column (including operator) are spaces
    const isSeparatorColumn = (col: number): boolean => {
        if (paddedOperatorLine[col] !== ' ') return false;
        for (const line of paddedNumberLines) {
            if (line[col] !== ' ') return false;
        }
        return true;
    };
    
    let grandTotal = 0;
    let col = maxLen - 1;
    
    while (col >= 0) {
        // Skip separator columns
        while (col >= 0 && isSeparatorColumn(col)) {
            col--;
        }
        if (col < 0) break;
        
        // Found a problem - collect all columns until we hit a separator
        const numbers: number[] = [];
        let operator = '+';
        
        while (col >= 0 && !isSeparatorColumn(col)) {
            // Get operator from this column if present
            if (paddedOperatorLine[col] !== ' ') {
                operator = paddedOperatorLine[col];
            }
            
            // Build a number from this column by reading digits top to bottom
            let digitStr = '';
            for (const line of paddedNumberLines) {
                const ch = line[col];
                if (ch !== ' ') {
                    digitStr += ch;
                }
            }
            
            if (digitStr.length > 0) {
                numbers.push(parseInt(digitStr));
            }
            col--;
        }
        
        // Calculate result based on operator
        let result: number;
        if (operator === '+') {
            result = numbers.reduce((sum, n) => sum + n, 0);
        } else if (operator === '*') {
            result = numbers.reduce((product, n) => product * n, 1);
        } else {
            throw new Error(`Unknown operator: ${operator}`);
        }
        
        grandTotal += result;
    }
    
    return grandTotal;
}
