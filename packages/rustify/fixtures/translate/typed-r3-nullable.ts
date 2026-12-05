export function fallbackNumber(value: number | null): number {
    return value ?? 7;
}
export function fallbackText(value: string | null): string {
    return value ?? "\uD800";
}
export function fallbackBoolean(value: boolean | null): boolean {
    return value ?? true;
}
export function noneIsSeven(): number {
    const maybe: number | null = null;
    return maybe ?? 7;
}
export function nativeOptionSome(): number | null {
    return 12;
}
export function nativeOptionNone(): number | null {
    return null;
}
export function reassignNullable(flag: boolean): number {
    let maybe: number | null = null;
    if (flag) {
        maybe = 20;
    }
    return maybe ?? 4;
}
export function reuseNullable(text: string | null): string {
    const result: string | null = text;
    return result ?? "없음";
}
export function ownLengthField(): number {
    const result = { length: 31, text: "x" };
    return result.length;
}

export function typeOfMaybe(value: number | null): string {
    return typeof value;
}
export function typeOfPrimitive(value: boolean): string {
    return typeof value;
}
export function typeOfText(value: string): string {
    return typeof value;
}
export function typeOfArray(values: number[]): string {
    return typeof values;
}
export function typeOfOwnObject(): string {
    const data = { count: 1, label: "x" };
    return typeof data;
}
export function typeOfNull(): string {
    return typeof null;
}
export function typeOfUndefined(): string {
    return typeof undefined;
}
