function day_5_1_parser(data: string): { rules: Record<string, Set<string>>, pages: string[][] } {
    const lines = data.split('\n');
    const rules: Record<string, Set<string>> = {};
    const pages: string[][] = [];
    let rulesParse = true;

    for (const line of lines) {
        if (line.trim() === '') {
            rulesParse = false;
            continue;
        }

        if (rulesParse) {
            const [key, value] = line.split('|');
            if (key && value) {
                if (!rules[key]) {
                    rules[key] = new Set();
                }
                rules[key].add(value);
            }
        }
        else {
            const updates = line.split(',');
            pages.push(updates);
        }
    }

    return { rules, pages };
}

export function day_5_2(data: string): number {

    const { rules, pages } = day_5_1_parser(data);
    let validOrderSum = 0;
    for (const page of pages) {
        let valid = true;
        for (let i = 0; i < page.length - 1; i++) {
            // out of order if a rule puts the next page first
            if (rules[page[i + 1]]?.has(page[i])) {
                valid = false;
                // swap elements and retsart scan
                const tmp = page[i];
                page[i] = page[i + 1];
                page[i + 1] = tmp;
                i = -1;
            }
        }
        // if the page was ever invalid, add the middle element to the sum
        if (!valid) {
            const mid = Math.round((page.length - 1) / 2);
            validOrderSum += parseInt(page[mid]);
        }
    }
    return validOrderSum;
}

export function day_5_1(data: string): number {

    const { rules, pages } = day_5_1_parser(data);
    let validOrderSum = 0;
    for (const page of pages) {
        let valid = true;
        for (let i = 0; i < page.length - 1; i++) {
            // out of order if a rule puts the next page first
            if (rules[page[i + 1]]?.has(page[i])) {
                valid = false;
                break;
            }
        }
        if (valid) {
            const mid = Math.round((page.length - 1) / 2);
            validOrderSum += parseInt(page[mid]);
        }
    }
    return validOrderSum;
}
