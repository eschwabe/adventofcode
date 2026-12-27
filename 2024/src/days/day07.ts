function day_7_evaluation(data: string, concatenation: boolean): number {
    const equations = data.split('\n').map(group => group.split(/:\W|\W/).map(group => parseInt(group)));
    let validSum = 0;

    function isValid(total: number, result: number, eq: number[]): boolean {
        if (eq.length === 0) {
            return total === result;
        }

        return isValid(total, result + eq[0], eq.slice(1)) ||
            isValid(total, result * eq[0], eq.slice(1)) ||
            (concatenation && isValid(total, parseInt(result.toString() + eq[0].toString()), eq.slice(1)));
    }

    for (const eq of equations) {
        if (isValid(eq[0], 0, eq.slice(1))) {
            validSum += eq[0];
        }
    }

    return validSum;
}

export function day_7_2(data: string): number {
    return day_7_evaluation(data, true)
}

export function day_7_1(data: string): number {
    return day_7_evaluation(data, false)
}
