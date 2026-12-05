import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from skill_parity import contract_hash, decide, trial_summary


def record(trials=2):
    c = dict(source_sha256='a'*64, candidate_sha256='b'*64, environment_sha256='c'*64,
             grader_sha256='d'*64, cases=[dict(id='case', task_sha256='e'*64, trials=trials,
                criteria=[dict(id='normal', effect='behavior', requirement='normal result'),
                          dict(id='boundary', effect='error', requirement='boundary result')])])
    return dict(schema='adf/skill-parity@1', contract=c, observations=[
        dict(case='case', trial=i, arm=arm, contract_sha256=contract_hash(c), run_id=f'{arm}-{i}',
             artifact=f'fixture:{arm}-{i}', obligations=[dict(gate=gate, verdict='PASS', sources=['fixture:check'])
                 for gate in ('normal', 'boundary')])
        for i in range(1, trials+1) for arm in ('source', 'candidate')])


class SkillParityTests(unittest.TestCase):
    def test_unassisted_contribution_is_separate_from_preservation(self):
        r = record(trials=1)
        r['contract']['unassisted_sha256'] = 'f' * 64
        h = contract_hash(r['contract'])
        for obs in r['observations']:
            obs['contract_sha256'] = h
        none = copy.deepcopy(r['observations'][0])
        none.update(arm='unassisted', run_id='none-1', artifact='fixture:none-1')
        none['obligations'][0]['verdict'] = 'FAIL'
        r['observations'].append(none)
        before = copy.deepcopy(r)
        out = decide(r)
        self.assertEqual(out['verdict'], 'PASS')
        self.assertEqual([c['status'] for c in out['contribution']['cells']],
                         ['CONTRIBUTION_OBSERVED', 'NO_CONTRIBUTION_OBSERVED'])
        self.assertEqual(r, before)
        r['observations'][1]['obligations'][0]['verdict'] = 'FAIL'
        out = decide(r)
        self.assertEqual(out['verdict'], 'FAIL')
        self.assertEqual(out['contribution']['cells'][0]['status'], 'UNKNOWN')

    def test_unassisted_missing_and_invalid_receipts(self):
        r = record(trials=1)
        self.assertNotIn('contribution', decide(r))
        none = copy.deepcopy(r['observations'][0])
        none.update(arm='unassisted', run_id='none-1', artifact='fixture:none-1')
        r['observations'].append(none)
        with self.assertRaises(ValueError):
            decide(r)
        r['observations'].pop()
        r['contract']['unassisted_sha256'] = 'f' * 64
        for obs in r['observations']:
            obs['contract_sha256'] = contract_hash(r['contract'])
        out = decide(r)
        self.assertEqual(out['verdict'], 'PASS')
        self.assertTrue(all(c['status'] == 'UNKNOWN' for c in out['contribution']['cells']))
        none['contract_sha256'] = contract_hash(r['contract'])
        none['obligations'][0]['sources'] = []
        r['observations'].append(none)
        self.assertEqual(decide(r)['contribution']['cells'][0]['status'], 'UNKNOWN')
        r['observations'].append(copy.deepcopy(none))
        with self.assertRaises(ValueError):
            decide(r)
        r['contract']['unassisted_sha256'] = ''
        with self.assertRaises(ValueError):
            decide(r)

    def test_preserved_and_no_mutation(self):
        r = record(); before = copy.deepcopy(r)
        result = decide(r)
        self.assertEqual(result['verdict'], 'PASS')
        self.assertEqual(len(result['comparisons']), 4)
        self.assertEqual(r, before)

    def test_required_effect_coverage(self):
        for required, expected, missing in ((['behavior', 'error'], 'PASS', []),
                                           (['behavior', 'error', 'uncovered'], 'UNKNOWN', ['uncovered'])):
            r = record(trials=1)
            r['contract']['required_effects'] = required
            for obs in r['observations']:
                obs['contract_sha256'] = contract_hash(r['contract'])
            out = decide(r)
            self.assertEqual(out['verdict'], expected)
            self.assertEqual(out['effect_coverage'], dict(verdict=expected, missing=missing))
            r['observations'][1]['obligations'][0]['verdict'] = 'FAIL'
            self.assertEqual(decide(r)['verdict'], 'FAIL')

    def test_invalid_and_stale_effect_inventory(self):
        for required in ([], ['behavior', 'behavior'], [''], 'behavior', [True]):
            r = record(trials=1)
            r['contract']['required_effects'] = required
            for obs in r['observations']:
                obs['contract_sha256'] = contract_hash(r['contract'])
            with self.assertRaises(ValueError):
                decide(r)
        r = record(trials=1)
        r['contract']['required_effects'] = ['behavior', 'error']
        with self.assertRaises(ValueError):
            decide(r)

    def test_loss_cannot_be_averaged_away_by_gain(self):
        r = record()
        r['observations'][0]['obligations'][0]['verdict'] = 'FAIL'
        r['observations'][1]['obligations'][1]['verdict'] = 'FAIL'
        out = decide(r)
        self.assertEqual(out['verdict'], 'FAIL')
        self.assertEqual([x['status'] for x in out['comparisons'][:2]], ['GAIN', 'LOSS'])

    def test_both_fail_or_gain_is_not_preservation(self):
        for other in ('FAIL', 'PASS'):
            r = record()
            r['observations'][0]['obligations'][0]['verdict'] = 'FAIL'
            r['observations'][1]['obligations'][0]['verdict'] = other
            out = decide(r)
            self.assertEqual(out['verdict'], 'UNKNOWN')
            self.assertEqual(out['comparisons'][0]['status'], 'BOTH_FAIL' if other == 'FAIL' else 'GAIN')

    def test_missing_trial_criterion_or_sources_is_unknown(self):
        for change in (lambda r: r['observations'].pop(),
                       lambda r: r['observations'][0]['obligations'].pop(),
                       lambda r: r['observations'][0]['obligations'][0].update(sources=[]),
                       lambda r: r['observations'][0]['obligations'][0].update(verdict='UNKNOWN')):
            r = record(); change(r)
            self.assertEqual(decide(r)['verdict'], 'UNKNOWN')

    def test_stale_contract_and_duplicate_receipts_rejected(self):
        for change in (lambda r: r['contract'].update(grader_sha256='f'*64),
                       lambda r: r['observations'].append(r['observations'][0]),
                       lambda r: r['observations'][1].update(run_id=r['observations'][0]['run_id']),
                       lambda r: r['observations'][0]['obligations'].append(r['observations'][0]['obligations'][0]),
                       lambda r: r['observations'][0].update(trial=True),
                       lambda r: r['observations'][0]['obligations'][0].update(gate='unplanned')):
            r = record(); change(r)
            with self.assertRaises(ValueError):
                decide(r)

    def test_actual_behavior_not_implementation(self):
        def original(s):
            return s.strip().casefold()
        def equivalent(s):
            return (s.strip()).casefold()
        def lossy(s):
            return s.strip()
        def observe(fn, value, expected):
            return 'PASS' if fn(value) == expected else 'FAIL'
        for candidate, expected in ((equivalent, 'PASS'), (lossy, 'FAIL')):
            r = record(trials=1)
            for obs, fn in zip(r['observations'], (original, candidate)):
                for row, args in zip(obs['obligations'], [(' alice ', 'alice'), (' ALICE ', 'alice')]):
                    row['verdict'] = observe(fn, *args)
            self.assertEqual(decide(r)['verdict'], expected)

    def test_trial_summary_distinguishes_any_from_all(self):
        r = record(trials=3)
        r['observations'][1]['obligations'][0]['verdict'] = 'FAIL'
        r['observations'][3]['obligations'][1]['verdict'] = 'FAIL'
        out = decide(r)
        s = trial_summary(out['comparisons'])[0]
        self.assertEqual(s['trials'], 3)
        self.assertEqual(s['source'], dict(first='PASS', passed=3, failed=0, unknown=0,
                                           any_pass='PASS', all_pass='PASS'))
        self.assertEqual(s['candidate'], dict(first='FAIL', passed=1, failed=2, unknown=0,
                                              any_pass='PASS', all_pass='FAIL'))
        self.assertEqual(out['verdict'], 'FAIL')
        r['observations'][5]['obligations'][0]['verdict'] = 'FAIL'
        s = trial_summary(decide(r)['comparisons'])[0]['candidate']
        self.assertEqual((s['passed'], s['any_pass'], s['all_pass']), (0, 'FAIL', 'FAIL'))

    def test_trial_summary_unknown_and_no_cross_trial_credit(self):
        r = record(trials=3)
        r['observations'][1]['obligations'][0]['verdict'] = 'FAIL'
        r['observations'][3]['obligations'][1]['verdict'] = 'FAIL'
        r['observations'].pop()
        s = trial_summary(decide(r)['comparisons'])[0]['candidate']
        self.assertEqual(s, dict(first='FAIL', passed=0, failed=2, unknown=1,
                                 any_pass='UNKNOWN', all_pass='FAIL'))
        r = record(trials=1)
        r['observations'][1]['obligations'][0]['sources'] = []
        s = trial_summary(decide(r)['comparisons'])[0]['candidate']
        self.assertEqual((s['any_pass'], s['all_pass']), ('UNKNOWN', 'UNKNOWN'))

    def test_trial_summary_cli_is_opt_in(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / 'parity.json'
            p.write_text(json.dumps(record()))
            cmd = [sys.executable, str(Path(__file__).with_name('skill_parity.py')), str(p)]
            plain = subprocess.run(cmd, capture_output=True, text=True, check=True)
            detailed = subprocess.run(cmd + ['--trial-summary'], capture_output=True, text=True, check=True)
            out = json.loads(detailed.stdout)
            summary = out.pop('trial_summary')
            self.assertEqual(out, json.loads(plain.stdout))
            self.assertEqual(summary[0]['candidate']['passed'], 2)

    def test_cli_and_ambiguous_json(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / 'parity.json'
            r = record()
            bad = copy.deepcopy(r); bad['observations'][1]['obligations'][0]['verdict'] = 'FAIL'
            for raw, code, verdict in ((json.dumps(r), 0, 'PASS'), (json.dumps(bad), 2, 'FAIL'),
                (json.dumps(r).replace('"verdict": "PASS"', '"verdict": "FAIL", "verdict": "PASS"', 1), 3, 'UNKNOWN'),
                ('{}', 3, 'UNKNOWN')):
                p.write_text(raw)
                result = subprocess.run([sys.executable, str(Path(__file__).with_name('skill_parity.py')), str(p)],
                                        cwd=tmp, capture_output=True, text=True)
                self.assertEqual(result.returncode, code, result.stderr)
                self.assertEqual(json.loads(result.stdout)['verdict'], verdict)


if __name__ == '__main__':
    unittest.main()
