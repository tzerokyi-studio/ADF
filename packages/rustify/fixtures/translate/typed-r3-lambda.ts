export function twice(n: number): number {
    const run = (x: number): number => x + x;
    return run(n);
}
export function calc(n: number): number {
    const mul = (x: number, y: number): number => x * y;
    const plus = (x: number, y: number): number => x + y;
    return plus(mul(n, 3), 1);
}
export function select(n: number): string {
    const choice = (x: number): string => x > 0 ? "양수" : "기타";
    return choice(n);
}
export function negate(flag: boolean): boolean {
    const flip = (x: boolean): boolean => !x;
    return flip(flag);
}
export function greeting(s: string): string {
    const append = (a: string, b: string): string => a + b;
    return append(s, "🐈");
}
export function fixed(): number {
    const answer = (): number => 42;
    return answer();
}
export function blockBody(n: number): number {
    const square = (v: number): number => { return v * v; };
    return square(n);
}
