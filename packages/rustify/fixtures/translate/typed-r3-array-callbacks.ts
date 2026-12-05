export function mapNumbers(): number[] {
    const source = [1, 2, 3];
    return source.map((x: number): number => x * 2);
}
export function mapToBoolean(): boolean[] {
    const source = [1, -2, 0, 8];
    return source.map((x: number): boolean => x > 0);
}
export function filterNumbers(): number[] {
    const source = [1, 2, 3, 4, 5];
    return source.filter((x: number): boolean => x > 2);
}
export function filterBoolean(): boolean[] {
    const source = [true, false, true];
    return source.filter((value: boolean): boolean => value);
}
export function mapStrings(): string[] {
    const source = ["가", "나", "🐈"];
    return source.map((value: string): string => value + "!");
}
export function filterStrings(): string[] {
    const source = ["", "한", "🐈", "한국"];
    return source.filter((word: string): boolean => word.length > 1);
}
export function mapEmpty(): number[] {
    const source: number[] = [];
    return source.map((value: number): number => value + 1);
}

export function everyPositive(): boolean {
    const source = [1, 2, 3];
    return source.every((value: number): boolean => value > 0);
}
export function someNegative(): boolean {
    const source = [1, 0, -2];
    return source.some((value: number): boolean => value < 0);
}
export function everyEmpty(): boolean {
    const source: number[] = [];
    return source.every((value: number): boolean => value > 0);
}
export function someEmpty(): boolean {
    const source: number[] = [];
    return source.some((value: number): boolean => value > 0);
}
export function reduceSum(): number {
    const source = [1, 2, 3, 4];
    return source.reduce((sum: number, x: number): number => sum + x, 0);
}
export function reduceString(): string {
    const source = ["가", "나", "🐈"];
    return source.reduce((text: string, part: string): string => text + part, "");
}
export function reduceEmpty(): number {
    const source: number[] = [];
    return source.reduce((sum: number, x: number): number => sum + x, 10);
}
