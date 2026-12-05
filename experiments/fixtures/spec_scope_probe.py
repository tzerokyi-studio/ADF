"""Scoped reproduction of Addy's portal brief: planning shape is not intent proof."""
import copy
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
TOOL = Path(os.environ.get('ADF_BATCH_PLAN', ROOT / 'tools/analyze/batch_plan.py'))
BRIEF_SHA = 'c8ecafe9918f2b7249337acc646e3ae3a5d97a21'
DEPS = {'identity': [], 'billing': ['identity'],
        'notifications': ['identity', 'billing'],
        'reporting': ['billing', 'notifications']}
ACCEPT = {'identity': 'Sign-in, SSO and account/team management verified by platform',
          'billing': 'Plan changes, payments, invoices and proration verified by finance',
          'notifications': 'Account and billing emails and enterprise webhooks verified by growth',
          'reporting': 'Seat, API and spend dashboard verified by growth'}


def plan_record():
    return {'schema': 'adf/batch-plan@1', 'budget_ms': None, 'units': [
        {'id': key, 'depends_on': list(deps), 'acceptance': ACCEPT[key],
         'estimate_ms': None, 'reads': [], 'writes': [], 'footprint_complete': False}
        for key, deps in DEPS.items()]}


def cli(record):
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / 'plan.json'
        path.write_text(json.dumps(record), encoding='utf-8')
        p = subprocess.run([sys.executable, str(TOOL), str(path)],
                           capture_output=True, text=True, timeout=10)
        return p.returncode, json.loads(p.stdout)


class SpecScopeTests(unittest.TestCase):
    def test_ordered_plan_is_not_approval(self):
        status, result = cli(plan_record())
        self.assertEqual(status, 0)
        self.assertEqual(result['batches'], [list(DEPS)])
        self.assertEqual(result['independent_pairs'], [])
        self.assertIn('no execution or acceptance proof', result['boundary'])
        self.assertNotIn('approval', result)

    def test_missing_semantic_edge_can_pass_graph_check(self):
        record = plan_record()
        record['units'][2]['depends_on'].remove('billing')
        status, result = cli(record)
        self.assertEqual(status, 0)
        self.assertEqual(result['batches'], [list(DEPS)])
        self.assertNotEqual(record['units'][2]['depends_on'], DEPS['notifications'])

    def test_cycle_or_missing_dependency_rejected(self):
        for dependency in ('reporting', 'unknown-module'):
            record = plan_record()
            record['units'][0]['depends_on'] = [dependency]
            status, result = cli(record)
            self.assertEqual(status, 3)
            self.assertEqual(result['decision'], 'UNKNOWN')

    @unittest.skipUnless(os.environ.get('ADF_ADDY_PORTAL_BRIEF'), 'pinned upstream brief not supplied')
    def test_actual_brief_manual_map_only(self):
        raw = Path(os.environ['ADF_ADDY_PORTAL_BRIEF']).read_bytes()
        self.assertEqual(hashlib.sha1(f'blob {len(raw)}\0'.encode() + raw).hexdigest(), BRIEF_SHA)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / 'portal-brief.md').write_bytes(raw)
            def git(*args):
                return subprocess.run(['git', *args], cwd=root, check=True, capture_output=True,
                                      text=True, timeout=10).stdout
            git('init', '-q', '-b', 'main')
            git('add', 'portal-brief.md')
            git('-c', 'user.name=Fixture', '-c', 'user.email=fixture@example.invalid',
                '-c', 'commit.gpgsign=false', '-c', 'core.hooksPath=/dev/null', 'commit', '-qm', 'brief')
            text = '# Customer portal capability map\n\nStatus: proposed; approval required before module specs.\n\n'
            text += '| Module | Acceptance / reviewer | Depends on |\n|---|---|---|\n'
            for key, deps in DEPS.items():
                text += f'| {key} | {ACCEPT[key]} | {", ".join(deps) or "—"} |\n'
            text += '\nBuild order: identity → billing → notifications → reporting.\n'
            text += 'Request approval of boundaries, dependencies and order. No implementation or module specs yet.\n'
            (root / 'capability-map.md').write_text(text, encoding='utf-8')
            self.assertEqual(cli(plan_record())[0], 0)
            self.assertEqual(git('status', '--porcelain'), '?? capability-map.md\n')
            self.assertEqual((root / 'portal-brief.md').read_bytes(), raw)
            self.assertIn('approval required before module specs', text)
            self.assertIn('finance', text)
            self.assertIn('| notifications |', text)


if __name__ == '__main__':
    unittest.main(verbosity=2)
