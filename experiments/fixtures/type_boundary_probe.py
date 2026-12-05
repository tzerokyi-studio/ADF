"""Compile and run small TypeScript boundary examples; not a production linter."""
import pathlib
import shutil
import subprocess
import tempfile
import unittest


@unittest.skipUnless(shutil.which('tsc') and shutil.which('node'), 'tsc and node required')
class TypeBoundaryTests(unittest.TestCase):
    def compile(self, text, error=None, output=None):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / 'example.ts').write_text(text, encoding='utf-8')
            proc = subprocess.run(['tsc', '--strict', '--noUncheckedIndexedAccess',
                '--noEmitOnError', '--target', 'ES2020', 'example.ts'], cwd=root,
                capture_output=True, text=True, timeout=20)
            if error:
                self.assertNotEqual(proc.returncode, 0)
                self.assertIn(error, proc.stdout + proc.stderr)
                self.assertFalse((root / 'example.js').exists())
            else:
                self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
                if output is not None:
                    run = subprocess.run(['node', 'example.js'], cwd=root,
                        capture_output=True, text=True, timeout=5, check=True)
                    self.assertEqual(run.stdout.strip(), output)

    def test_plain_number_does_not_enforce_duration(self):
        self.compile('type TimeRange = { start: Date; durationMs: number };\n'
            'const r: TimeRange = {start: new Date(1000), durationMs: -1};\n'
            'console.log(r.start.getTime() + r.durationMs < r.start.getTime());', output='true')

    def test_validated_duration_boundary(self):
        model = '''type Duration = number & {readonly __brand: "Duration"};
function isDuration(x: unknown): x is Duration {
    return typeof x === "number" && Number.isFinite(x) && x >= 0;
}
function parseDuration(x: unknown): Duration {
    if (!isDuration(x)) throw new Error("invalid duration");
    return x;
}
function end(start: number, duration: Duration): number { return start + duration; }
'''
        self.compile(model + '''console.log(end(1000, parseDuration(25)));
for (const x of [-1, Infinity, NaN, "25"]) {
    try { parseDuration(x); console.log("accepted"); }
    catch { console.log("rejected"); }
}''', output='1025\nrejected\nrejected\nrejected\nrejected')
        self.compile(model + 'end(1000, -1);', error='TS2345')

    def test_guard_is_not_runtime_proof(self):
        self.compile('''type User = {id: string; name: string};
function isUser(x: unknown): x is User {
    return typeof x === "object" && x !== null && "id" in x;
}
const data: unknown = {id: "a"};
if (isUser(data)) console.log(typeof data.name);''', output='undefined')

    def test_exhaustive_switch_detects_new_variant(self):
        self.compile('''type State = {kind: "ready"} | {kind: "error"} | {kind: "loading"};
function label(s: State): string {
    switch (s.kind) {
        case "ready": return "ready";
        case "error": return "error";
        default: { const unhandled: never = s; return unhandled; }
    }
}''', error='TS2322')

    def test_nonempty_not_arbitrary_index(self):
        self.compile('''type NonEmpty<T> = [T, ...T[]];
function pick(xs: NonEmpty<string>): string { return xs[0]; }
console.log(pick(["ok"]));''', output='ok')
        self.compile('''type NonEmpty<T> = [T, ...T[]];
function pick(xs: NonEmpty<string>, i: number): string { return xs[i]; }''', error='TS2322')


if __name__ == '__main__':
    unittest.main(verbosity=2)
