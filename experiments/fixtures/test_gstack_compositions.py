"""Scoped Gstack composition counterexamples using existing ADF owners.

Disposable local Git, actual Python checker processes and finite supplied
receipt/coverage observations. No external provider or agent calls.
"""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from defect_yield import summarize
from effect_receipts import assess as effects
from keyed_rows import compare_keyed_rows


def run(argv, root, **kw):
    return subprocess.run(argv, cwd=root, capture_output=True, text=True,
                          timeout=10, **kw)


class GstackCompositionTests(unittest.TestCase):
    def test_staged_skill_publish_exact_tested_commit_without_clobber(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            env = dict(os.environ, GIT_CONFIG_NOSYSTEM='1', GIT_CONFIG_GLOBAL=os.devnull,
                       GIT_AUTHOR_NAME='Fixture', GIT_AUTHOR_EMAIL='fixture@example.invalid',
                       GIT_COMMITTER_NAME='Fixture', GIT_COMMITTER_EMAIL='fixture@example.invalid')
            def git(*args, check=True):
                return run(['git', *args], root, env=env, check=check)
            git('init', '-q', '-b', 'stage')
            script = root / 'scrape.py'
            script.write_text("from pathlib import Path\nprint(Path('sample.txt').read_text().strip().upper())\n")
            (root / 'sample.txt').write_text('sample')
            git('add', 'scrape.py', 'sample.txt')
            git('commit', '-qm', 'candidate')
            candidate = git('rev-parse', 'HEAD').stdout.strip()
            staged = git('show', candidate + ':scrape.py').stdout
            observed = run([sys.executable, 'scrape.py'], root, check=True)
            self.assertEqual(observed.stdout.strip(), 'SAMPLE')
            self.assertEqual(script.read_text(), staged)
            published = 'refs/heads/published'
            self.assertNotEqual(git('show-ref', '--verify', published, check=False).returncode, 0)
            script.write_text("print('drifted')\n")
            git('add', 'scrape.py')
            git('commit', '-qm', 'unverified change')
            later = git('rev-parse', 'HEAD').stdout.strip()
            zero = '0' * len(candidate)
            git('update-ref', published, candidate, zero)
            self.assertEqual(git('rev-parse', published).stdout.strip(), candidate)
            self.assertEqual(git('show', published + ':scrape.py').stdout, staged)
            collision = git('update-ref', published, later, zero, check=False)
            self.assertNotEqual(collision.returncode, 0)
            self.assertEqual(git('rev-parse', published).stdout.strip(), candidate)

    def test_health_capture_does_not_inherit_parser_exit_or_tail(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            checked = run([sys.executable, '-c',
                           "import sys; print('error: first', file=sys.stderr); "
                           "print('later\\n'*60); sys.exit(127)"], root)
            self.assertEqual(checked.returncode, 127)
            self.assertIn('error: first', checked.stderr)
            self.assertNotIn('error: first', checked.stdout.splitlines()[-50:])
            display = run([sys.executable, '-c', "print('formatted')"], root)
            self.assertEqual(display.returncode, 0)
            self.assertNotEqual(checked.returncode, 0)

    def test_health_trend_requires_identical_checked_population(self):
        def projection(rows):
            return [(key, tool) for key, (tool, score) in rows.items() if score is not None]
        before = {'lint': ('tool@1', 10), 'test': ('runner@1', 0)}
        after = {'lint': ('tool@1', 10), 'test': ('runner@1', None)}
        comparison = compare_keyed_rows(projection(before), projection(after))
        self.assertEqual(comparison['missing'], ['test'])
        self.assertEqual(sum(v for _, v in projection_scores(after)), 10)
        same_scope = {'lint': ('tool@1', 7), 'test': ('runner@1', 8)}
        self.assertEqual(compare_keyed_rows(projection(before), projection(same_scope)),
                         {'expected_count': 2, 'observed_count': 2, 'missing': [],
                          'unexpected': [], 'changed': []})
        changed_tool = {'lint': ('tool@2', 10), 'test': ('runner@1', 0)}
        self.assertEqual(compare_keyed_rows(projection(before), projection(changed_tool))['changed'], ['lint'])

    def test_retirement_requires_independent_detection_not_test_count(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            target = root / 'behavior.py'
            good = "def clean(s): return s.strip().casefold()\n"
            mutant = "def clean(s): return s.strip()\n"
            probes = {'strong': "from behavior import clean; assert clean(' ALICE ') == 'alice'",
                      'weak': "from behavior import clean; assert clean(' alice ') == 'alice'"}
            outcomes = {}
            for key, probe in probes.items():
                target.write_text(good)
                baseline = run([sys.executable, '-B', '-c', probe], root)
                self.assertEqual(baseline.returncode, 0)
                target.write_text(mutant)
                negative = run([sys.executable, '-B', '-c', probe], root)
                target.write_text(good)
                self.assertEqual(run([sys.executable, '-B', '-c', probe], root).returncode, 0)
                if negative.returncode:
                    self.assertIn('AssertionError', negative.stderr)
                outcomes[key] = 'KILLED' if negative.returncode else 'SURVIVED'
            self.assertEqual(summarize(outcomes)['counts']['KILLED'], 1)
            self.assertEqual(outcomes, {'strong': 'KILLED', 'weak': 'SURVIVED'})

    def test_handoff_requires_receiver_registration_before_predecessor_release(self):
        expected = {'watch:pr': 'pr-head-digest', 'watch:timer': 'schedule-digest'}
        registered = [('watch:pr', 'successor:1', 'pr-head-digest')]
        self.assertEqual(effects(expected, registered, complete=False)['verdict'], 'UNKNOWN')
        self.assertEqual(effects(expected, registered, complete=True)['verdict'], 'FAIL')
        registered.append(('watch:timer', 'successor:2', 'schedule-digest'))
        self.assertEqual(effects(expected, registered, complete=True)['verdict'], 'PASS')
        self.assertEqual(effects(expected, registered + [
            ('watch:timer', 'successor:3', 'schedule-digest')], complete=True)['verdict'], 'FAIL')
        self.assertEqual(effects(expected, [registered[0],
            ('watch:timer', 'successor:2', 'other-schedule')], complete=True)['verdict'], 'FAIL')


def projection_scores(rows):
    return [(key, score) for key, (_, score) in rows.items() if score is not None]


if __name__ == '__main__':
    unittest.main()
