export function objectNumber(): number {
    const data = { count: 7, text: "안녕", active: true };
    return data.count;
}
export function objectText(): string {
    const data = { text: "\uD800", count: 1 };
    return data.text;
}
export function ownKeys(): string[] {
    const data = { alpha: 1, beta: 2 };
    return Object.keys(data);
}
export function ownValues(): number[] {
    const data = { alpha: 1, beta: 2 };
    return Object.values(data);
}
export function ownFlag(): boolean {
    const data = { alpha: 1, beta: 2 };
    return Object.hasOwn(data, "beta");
}
export function ownMissing(): boolean {
    const data = { alpha: 1, beta: 2 };
    return Object.hasOwn(data, "gamma");
}
export function ownBoolean(): boolean {
    const data = { flag: true, mark: false };
    return data.flag;
}
export function strictRound(x: number): number { return Math.round(x); }
export function strictMax(x: number, y: number, z: number): number { return Math.max(x, y, z); }
export function strictMin(x: number, y: number, z: number): number { return Math.min(x, y, z); }
export function emptyMax(): number { return Math.max(); }
export function emptyMin(): number { return Math.min(); }
export function isFiniteNumber(x: number): boolean { return Number.isFinite(x); }
export function isNaNNumber(x: number): boolean { return Number.isNaN(x); }
export function isIntegerNumber(x: number): boolean { return Number.isInteger(x); }
export function isSafeNumber(x: number): boolean { return Number.isSafeInteger(x); }

export function whileJumps(limit: number): number {
    let index = 0;
    let total = 0;
    while (index < limit) {
        index = index + 1;
        if (index === 2) { continue; }
        if (index > 5) { break; }
        total = total + index;
    }
    return total;
}
export function doBreak(limit: number): number {
    let index = 0;
    do {
        index = index + 1;
        if (index >= 3) { break; }
    } while (index < limit);
    return index;
}
export function forBreak(limit: number): number {
    let total = 0;
    for (let index = 0; index < limit; index++) {
        if (index >= 3) { break; }
        total = total + index;
    }
    return total;
}
export function forOfJumps(): number {
    const values = [1, 2, 3, 4];
    let total = 0;
    for (const item of values) {
        if (item === 2) { continue; }
        if (item === 4) { break; }
        total = total + item;
    }
    return total;
}
export function switchBreak(n: number): number {
    let result = 0;
    switch (n) {
        case 1: result = 5; break;
        case 2: result = 8; break;
        default: result = 13; break;
    }
    return result;
}
export function switchNoDefault(n: number): string {
    switch (n) {
        case 1: return "one";
        case 2: return "two";
    }
    return "other";
}

export function directDoBreak(x: number): number {
    do { break; } while (x < 2);
    return x;
}
export function directForOfBreak(): number {
    const arr = [1, 2];
    let s = 0;
    for (const x of arr) { break; }
    return s;
}
export function directForOfContinue(): number {
    const arr = [1, 2];
    let s = 0;
    for (const x of arr) { continue; }
    return s;
}
