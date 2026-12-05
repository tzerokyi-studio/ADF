import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from geometry import evaluate

TRACK = [10, 20, 100, 8]
SCHEMA = 'adf/tzaim-geometry-observation@1'
MASK = {'kind': 'capsule', 'rect': TRACK, 'radius': 4}


def shape(role, bounds, radius=4, clip=None):
    return {'role': role, 'rect': bounds, 'radius': radius, 'clip': clip}


def case(fraction, painted):
    return {'kind': 'progress_rail_masked', 'track': TRACK, 'mask': MASK,
            'fraction': fraction, 'painted': painted}


class ProgressRailTests(unittest.TestCase):
    def verdict(self, observation, expected):
        result = evaluate({'schema': SCHEMA, 'checks': [observation]}, {})
        self.assertEqual(result['verdict'], expected, result)

    def test_known_plans(self):
        track = shape('track', TRACK)
        for fraction, painted in [
            (0, [track]),
            (0.001, [track, shape('fill', [2.1, 20, 8, 8], clip='track')]),
            (0.02, [track, shape('fill', [4, 20, 8, 8], clip='track')]),
            (0.08, [track, shape('fill', [10, 20, 8, 8], clip='track')]),
            (0.5, [track, shape('fill', [10, 20, 50, 8], clip='track')]),
            (1, [shape('fill', TRACK, clip='track')]),
        ]:
            with self.subTest(fraction=fraction):
                self.verdict(case(fraction, painted), 'PASS')

    def test_wrong_shape_and_missing_mask(self):
        track = shape('track', TRACK)
        for fill in [shape('fill', [10, 23, 2, 2], 1, 'track'),
                     shape('fill', [4, 20, 8, 8]),
                     shape('fill', [5, 20, 8, 8], clip='track'),
                     shape('fill', [4, 20, 8, 8], 3, 'track')]:
            self.verdict(case(0.02, [track, fill]), 'FAIL')
        valid = case(0.02, [track, shape('fill', [4, 20, 8, 8], clip='track')])
        self.verdict(valid | {'mask': MASK | {'radius': 3}}, 'FAIL')
        self.verdict(valid | {'mask': MASK | {'kind': 'rectangle'}}, 'UNKNOWN')
        self.verdict(valid | {'kind': 'progress_rail'}, 'UNKNOWN')

    def test_tiny_width_not_swallowed_by_absolute_tolerance(self):
        track = shape('track', TRACK)
        self.verdict(case(0.00001, [track, shape('fill', [2.001, 20, 8, 8], clip='track')]), 'PASS')
        self.verdict(case(0.00001, [track, shape('fill', [2.002, 20, 8, 8], clip='track')]), 'FAIL')

    def test_endpoint_overpaint_and_missing_fill(self):
        track = shape('track', TRACK)
        full = shape('fill', TRACK, clip='track')
        for fraction, painted in [(0, [track, full]), (1, [track, full]),
                                  (0.001, [track]), (0.5, [full, track])]:
            self.verdict(case(fraction, painted), 'FAIL')

    def test_malformed_or_unsupported(self):
        track = shape('track', TRACK)
        for observation in [case(-0.1, [track]), case(1.1, [track]),
                            case(True, [track]), case(0, None),
                            case(0, [shape('unknown', TRACK)]),
                            case(0, [shape('track', [0, 0, 0, 8])]),
                            case(0, [shape('track', TRACK, float('nan'))]),
                            case(0, [track]) | {'track': [0, 0, 2, 8]}]:
            self.verdict(observation, 'UNKNOWN')

    def test_cli_mixed_known_failure_and_unknown(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'observations.json'
            track = shape('track', TRACK)
            document = {'schema': SCHEMA, 'checks': [case(0, [track]),
                case(1, [track, shape('fill', TRACK, clip='track')]), case(-1, [track])]}
            path.write_text(json.dumps(document), encoding='utf-8')
            result = subprocess.run([sys.executable, str(Path(__file__).with_name('geometry.py')), str(path)],
                                    capture_output=True, text=True, timeout=10)
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertEqual([row['verdict'] for row in json.loads(result.stdout)['checks']],
                             ['PASS', 'FAIL', 'UNKNOWN'])


if __name__ == '__main__':
    unittest.main()
