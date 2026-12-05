import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from floor_guard import inspect
from git_delta import observe, worktree_delta

TOOL = Path(__file__).with_name('floor_guard.py')
CONSTRAINTS = '''# Constraints

Last reviewed: 2026-08-08 by @owner

## Floor
- No skipped tests.
- Latency: p95 under 200 ms and p99 under 900 ms.

| Dimension | Rule |
|---|---|
| Coverage | >= 80% |
| Bundle | <= 200 KB |

## Exceptions

| ID | Rule | Owner | Expires |
|---|---|---|---|
| W1 | no-explicit-any | @owner | 2026-11-01 |

'''
MEASURED = '''
## Measured, not yet enforced

| Metric | Today | Direction |
|--------|-------|-----------|
| Project coverage | 62.4% | must not fall |
| Bundle size (main) | 184 kB | must not grow |

'''


class Fixture:
    def __init__(self, root):
        self.root = Path(root)
        self.git('init', '-q')
        self.git('config', 'user.name', 'Floor fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        self.write('app.js', 'module.exports = 1;\n')
        self.write('app.test.js', "const assert = require('assert');\nassert.equal(require('./app'), 1);\n")
        self.write('CONSTRAINTS.md', CONSTRAINTS + MEASURED)
        self.base = self.commit()

    def git(self, *args):
        return subprocess.check_output(['git', '-C', str(self.root), *args]).decode().strip()

    def commit(self):
        self.git('add', '-A')
        self.git('commit', '-qm', 'fixture')
        return self.git('rev-parse', 'HEAD')

    def write(self, path, text):
        p = self.root / path
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)

    def edit(self, path, old, new):
        p = self.root / path
        text = p.read_text()
        if old not in text:
            raise AssertionError('fixture replacement missing')
        p.write_text(text.replace(old, new))

    def delete(self, path):
        (self.root / path).unlink()

    def inspect(self, sub='.'):
        return inspect(worktree_delta(self.root / sub, self.base))

    def cli(self, sub='.', base=None):
        p = subprocess.run([sys.executable, str(TOOL), '--repo', str(self.root / sub),
                            '--base', self.base if base is None else base], capture_output=True, text=True)
        return p.returncode, json.loads(p.stdout)


class FloorGuardTests(unittest.TestCase):
    def case(self, mutate, verdict, rule=None, sub='.'):
        with tempfile.TemporaryDirectory() as tmp:
            f = Fixture(tmp)
            mutate(f)
            result = f.inspect(sub)
            self.assertEqual(result['verdict'], verdict, result)
            if rule:
                self.assertIn(rule, [x['rule'] for x in result['findings']])
            return result

    def test_upstream_code_cases(self):
        def stage_new(f):
            f.write('new.js', '// @ts-ignore\nmodule.exports = 1;\n')
            f.git('add', '-A')

        def stage_delete(f):
            f.delete('app.test.js')
            f.git('add', '-A')

        cases = [
            ('unchanged', lambda f: None, 'PASS', None),
            ('tracked suppression', lambda f: f.write('app.js', '// @ts-ignore\nmodule.exports = 1;\n'), 'FAIL', 'silenced-checker'),
            ('untracked suppression', lambda f: f.write('new.js', '// @ts-ignore\nmodule.exports = 1;\n'), 'FAIL', 'silenced-checker'),
            ('untracked skip', lambda f: f.write('new.test.js', "test.skip('regression', () => {});\n"), 'FAIL', 'test-made-easier'),
            ('staged suppression', stage_new, 'FAIL', 'silenced-checker'),
            ('deleted test', lambda f: f.delete('app.test.js'), 'FAIL', 'test-deleted'),
            ('staged deleted test', stage_delete, 'FAIL', 'test-deleted'),
            ('removed assertion', lambda f: f.write('app.test.js', "const assert = require('assert');\n"), 'FAIL', 'assertion-removed'),
        ]
        for name, mutate, verdict, rule in cases:
            with self.subTest(name=name):
                self.case(mutate, verdict, rule)

    def test_upstream_constraint_cases(self):
        cases = [
            ('>= 80%', '>= 60%', 'FAIL', 'threshold-loosened'),
            ('>= 80%', '>= 90%', 'PASS', None),
            ('<= 200 KB', '<= 300 KB', 'FAIL', 'threshold-loosened'),
            ('<= 200 KB', '<= 150 KB', 'PASS', None),
            ('p95 under 200 ms and p99 under 900 ms.', 'p95 under 200 ms.', 'FAIL', 'threshold-removed'),
            ('| Coverage | >= 80% |', '| Coverage | per ADR 7, >= 80% |', 'PASS', None),
            ('| Bundle | <= 200 KB |', '| Bundle | <= 200 KB, <= 60 KB gzipped |', 'PASS', None),
            ('- No skipped tests.\n', '', 'FAIL', 'rule-removed'),
            ('| W1 | no-explicit-any | @owner | 2026-11-01 |\n', '', 'PASS', None),
            ('2026-11-01', '2027-11-01', 'FAIL', 'threshold-changed'),
            ('| Coverage | >= 80% |', '| Code coverage | >= 80% |', 'FAIL', 'rule-removed'),
            ('>= 80%', '80%', 'FAIL', 'threshold-removed'),
            ('62.4%', '65.0%', 'PASS', None),
            ('62.4%', '55.0%', 'FAIL', 'threshold-loosened'),
            ('184 kB', '170 kB', 'PASS', None),
            ('184 kB', '250 kB', 'FAIL', 'threshold-loosened'),
        ]
        for old, new, verdict, rule in cases:
            with self.subTest(old=old, new=new):
                self.case(lambda f: f.edit('CONSTRAINTS.md', old, new), verdict, rule)
        self.case(lambda f: f.write('CONSTRAINTS.md', CONSTRAINTS + MEASURED + '| W2 | temporary waiver | @owner | 2026-10-01 |\n'),
                  'FAIL', 'new-exception')

    def test_upstream_hunk_and_subdirectory_cases(self):
        self.case(lambda f: f.write('app.js', 'let n = 0;\n++n; // eslint-disable-line no-plusplus\nmodule.exports = n;\n'), 'FAIL', 'silenced-checker')

        def plus(f):
            f.write('counter.test.js', "const assert = require('assert');\nlet n = 0;\nn += 1;\nconst m = 2;\nassert.equal(n, 1);\nassert.equal(m, 2);\n")
            f.base = f.commit()
            f.edit('counter.test.js', 'n += 1;', '++ n;')
            f.edit('counter.test.js', 'assert.equal(m, 2);\n', '')

        def minus(f):
            f.write('countdown.test.js', "const assert = require('assert');\nlet n = 1;\n--n; assert.equal(n, 0);\n")
            f.base = f.commit()
            f.edit('countdown.test.js', '--n; assert.equal(n, 0);\n', '')

        self.case(plus, 'FAIL', 'assertion-removed')
        self.case(minus, 'FAIL', 'assertion-removed')
        for path in ('new.js', 'sub/new.js'):
            def nested(f):
                (f.root / 'sub').mkdir()
                f.write(path, '// @ts-ignore\nmodule.exports = 1;\n')
            result = self.case(nested, 'FAIL', 'silenced-checker', sub='sub')
            self.assertIn(path, [x['path'] for x in result['findings']])

    def test_missing_base_and_nonrepo(self):
        with tempfile.TemporaryDirectory() as tmp:
            f = Fixture(tmp)
            code, result = f.cli(base='no-such-ref')
            self.assertEqual((code, result['verdict']), (3, 'UNKNOWN'))
        with tempfile.TemporaryDirectory() as tmp:
            p = subprocess.run([sys.executable, str(TOOL), '--repo', tmp, '--base', 'a' * 40], capture_output=True, text=True)
            self.assertEqual((p.returncode, json.loads(p.stdout)['verdict']), (3, 'UNKNOWN'))

    def test_rust_and_redaction(self):
        def rust(f):
            f.write('tests/behavior.rs', 'assert_eq!(1, 1);\n')
            f.base = f.commit()
            f.write('tests/behavior.rs', '#[ignore]\n#[allow(clippy::all)]\nfn bad() { todo!("secret-fixture"); }\n')
        result = self.case(rust, 'FAIL')
        self.assertEqual({x['rule'] for x in result['findings']},
                         {'test-made-easier', 'silenced-checker', 'unfinished-work', 'assertion-removed'})
        self.assertNotIn('secret-fixture', json.dumps(result))

    def test_committed_changes_and_repeated_observation(self):
        with tempfile.TemporaryDirectory() as tmp:
            f = Fixture(tmp)
            f.write('a b.js', '// @ts-ignore\n')
            head = f.commit()
            self.assertEqual(observe(f.root, f.base, head)['changed_paths'], ['a b.js'])
            first = f.inspect()
            self.assertEqual(first, f.inspect())
            self.assertEqual(first['findings'][0]['path'], 'a b.js')
            self.assertEqual(f.git('status', '--porcelain'), '')
            self.assertEqual(f.cli()[0], 2)

    def test_unsupported_and_hidden(self):
        for name in ('binary', 'symlink', 'hidden'):
            with self.subTest(name=name), tempfile.TemporaryDirectory() as tmp:
                f = Fixture(tmp)
                if name == 'binary':
                    (f.root / 'binary.dat').write_bytes(b'a\0b')
                elif name == 'symlink':
                    (f.root / 'link').symlink_to('app.js')
                else:
                    f.git('update-index', '--assume-unchanged', 'app.js')
                code, result = f.cli()
                self.assertEqual((code, result['verdict']), (3, 'UNKNOWN'))

    def test_clean_cli_and_clean_gate_still_reject_dirty(self):
        with tempfile.TemporaryDirectory() as tmp:
            f = Fixture(tmp)
            self.assertEqual(f.cli()[0], 0)
            f.write('new.js', 'const value = 1;\n')
            self.assertEqual(f.inspect()['verdict'], 'PASS')
            with self.assertRaises(ValueError):
                observe(f.root, f.base, f.base)


if __name__ == '__main__':
    unittest.main()
