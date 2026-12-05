import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from geometry import evaluate


def region(name, bounds, children=None, role='region'):
    return dict(id=name, rect=bounds, role=role, children=children or [])


def workspace():
    return region('root', [0, 0, 100, 80], [
        region('header', [0, 0, 100, 10]),
        region('body', [0, 10, 100, 60], [
            region('sidebar', [0, 10, 20, 60]),
            region('divider', [20, 10, 2, 60], role='splitter'),
            region('editor', [22, 10, 78, 60])]),
        region('footer', [0, 70, 100, 10])])


def case(root=None, complete=True):
    return dict(kind='workspace_partition', complete=complete,
                root=workspace() if root is None else root)


class PartitionTests(unittest.TestCase):
    def verdict(self, expected, observation):
        result = evaluate(dict(schema='adf/tzaim-geometry-observation@1',
                               checks=[observation]), {})
        self.assertEqual(result['verdict'], expected, result)
        return result['checks'][0]

    def test_nested_partition_and_named_splitter(self):
        self.verdict('PASS', case())
        self.verdict('PASS', case(region('root', [-1, 0, 1, 1], [
            region('a', [-1, 0, 0.3, 1]), region('b', [-0.7, 0, 0.7, 1])])))

    def test_nested_gap_and_outside(self):
        root = workspace()
        root['children'][1]['children'][2]['rect'] = [23, 10, 77, 60]
        self.assertIn({'region': 'body', 'kind': 'gap'},
                      self.verdict('FAIL', case(root))['evidence']['defects'])
        root['children'][1]['children'][2]['rect'] = [22, 10, 79, 60]
        self.verdict('FAIL', case(root))

    def test_gap_cannot_be_cancelled_by_overlap(self):
        root = region('root', [0, 0, 10, 10], [
            region('a', [0, 0, 6, 10]), region('b', [5, 0, 4, 10])])
        result = self.verdict('FAIL', case(root))
        self.assertIn({'region': 'root', 'kind': 'overlap', 'sites': ['a', 'b']},
                      result['evidence']['defects'])

    def test_incomplete_observation(self):
        root = workspace()
        root['children'].pop()
        self.verdict('UNKNOWN', case(root, False))
        self.verdict('FAIL', case(root))
        root['children'][1]['children'][2]['rect'] = [21, 10, 79, 60]
        self.verdict('FAIL', case(root, False))

    def test_content_and_overlay_not_structural_roles(self):
        for role in ('content', 'overlay', 'gutter'):
            root = workspace()
            root['children'][0]['role'] = role
            self.verdict('UNKNOWN', case(root))

    def test_invalid_or_unbounded_tree(self):
        root = workspace()
        root['children'][1]['children'][0]['id'] = 'header'
        self.verdict('UNKNOWN', case(root))
        root = workspace()
        root['children'][1]['children'][1]['children'] = [region('nested', [20, 10, 2, 60])]
        self.verdict('UNKNOWN', case(root))
        root = region('root', [0, 0, 129, 1], [region(str(i), [i, 0, 1, 1]) for i in range(129)])
        self.verdict('UNKNOWN', case(root))
        self.verdict('UNKNOWN', case(complete=1))
        self.verdict('UNKNOWN', case(region('root', [0, 0, 10, 10])))
        root = workspace()
        root['children'][0]['rect'][2] = True
        self.verdict('UNKNOWN', case(root))

    def test_actual_cli(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'observations.json'
            for obs, expected in ((case(), 0), (case(complete=False), 3)):
                path.write_text(json.dumps(dict(schema='adf/tzaim-geometry-observation@1', checks=[obs])))
                p = subprocess.run([sys.executable, str(Path(__file__).with_name('geometry.py')), str(path)],
                                   capture_output=True, text=True, timeout=10)
                self.assertEqual(p.returncode, expected, p.stdout + p.stderr)


if __name__ == '__main__':
    unittest.main()
