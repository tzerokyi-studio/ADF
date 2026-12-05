"""Exercise real cross-file regressions, then score controlled review reports."""
from fractions import Fraction
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools' / 'analyze'))
from review_yield import summarize

BASE = 'def quote(n):\n    if n < 1: raise ValueError("quantity")\n    return {"total": n * 100}\n'
CHANGE = 'def quote(n):\n    if n < 1: raise ValueError("quantity")\n    return {"total_cents": n * 100 - (n == 1)}\n'
CONSUMER = 'from quote import quote\ndef charge(n):\n    return quote(n)["total"]\n'
PROBE = '''import json, sys
sys.path.insert(0, '.')
from quote import quote
from consumer import charge
results = {}
for key, fn in [('amount', lambda: next(iter(quote(1).values()))),
                ('consumer', lambda: charge(2)),
                ('negative', lambda: quote(-1))]:
    try:
        results[key] = ['VALUE', fn()]
    except (KeyError, ValueError) as exc:
        results[key] = [type(exc).__name__, str(exc)]
print(json.dumps(results))
'''


def observe():
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)

        def git(*args):
            return subprocess.run(['git', *args], cwd=root, check=True,
                                  capture_output=True, text=True, timeout=10).stdout

        def execute():
            return json.loads(subprocess.run([sys.executable, '-I', '-B', '-c', PROBE],
                cwd=root, check=True, capture_output=True, text=True, timeout=10).stdout)

        git('init', '-q')
        (root / 'quote.py').write_text(BASE, encoding='utf-8')
        (root / 'consumer.py').write_text(CONSUMER, encoding='utf-8')
        git('add', '--', 'quote.py', 'consumer.py')
        before = execute()
        (root / 'quote.py').write_text(CHANGE, encoding='utf-8')
        changed = set(git('diff', '--name-only', '--').splitlines())
        after = execute()
        return before, after, changed


class ReviewBoundaryTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.before, cls.after, cls.changed = observe()
        cls.defects = {name: 'IN_DIFF' if file in cls.changed else 'OUTSIDE_DIFF'
                       for name, file in [('amount', 'quote.py'), ('consumer', 'consumer.py')]}

    def test_observed_regressions_and_unchanged_consumer(self):
        self.assertEqual(self.changed, {'quote.py'})
        self.assertEqual(self.before['amount'], ['VALUE', 100])
        self.assertEqual(self.after['amount'], ['VALUE', 99])
        self.assertEqual(self.before['consumer'], ['VALUE', 200])
        self.assertEqual(self.after['consumer'], ['KeyError', "'total'"])
        self.assertEqual(self.before['negative'], ['ValueError', 'quantity'])
        self.assertEqual(self.after['negative'], self.before['negative'])

    def test_diff_only_vs_connected_review(self):
        direct = {'1': ('MATCH', 'amount')}
        connected = direct | {'2': ('MATCH', 'consumer')}
        a = summarize(self.defects, direct, complete=True)
        b = summarize(self.defects, connected, complete=True)
        self.assertEqual(a['overall']['recall'], Fraction(1, 2))
        self.assertEqual(a['by_scope']['OUTSIDE_DIFF']['recall'], 0)
        self.assertEqual(b['overall']['recall'], 1)
        self.assertEqual(b['by_scope']['OUTSIDE_DIFF']['recall'], 1)

    def test_false_claim_against_observed_negative_control(self):
        self.assertEqual(self.after['negative'], ['ValueError', 'quantity'])
        report = {'1': ('MATCH', 'amount'), '2': ('MATCH', 'consumer'),
                  '3': ('FALSE', None)}
        r = summarize(self.defects, report, complete=True)
        self.assertEqual(r['overall']['recall'], 1)
        self.assertEqual(r['claim_precision'], Fraction(2, 3))

    def test_incomplete_report_not_certified(self):
        r = summarize(self.defects, {'1': ('MATCH', 'amount')}, complete=False)
        self.assertIsNone(r['overall']['recall'])
        self.assertIsNone(r['claim_precision'])


if __name__ == '__main__':
    unittest.main()
