import subprocess
import unittest


class CommandStatusProbe(unittest.TestCase):
    def test_output_wrapper_can_mask_failure(self):
        failing = "(printf 'build error\\n' >&2; exit 7)"
        for command, expected in (
            (failing, 7),
            (failing + ' 2>&1 | head -100', 0),
            (failing + " 2>&1 || echo 'checker not configured'", 0),
            ('set -o pipefail; ' + failing + ' 2>&1 | head -100', 7),
        ):
            with self.subTest(command=command):
                result = subprocess.run(['bash', '-c', command], capture_output=True, text=True, check=False)
                self.assertEqual(result.returncode, expected)
                self.assertIn('build error', result.stdout + result.stderr)


if __name__ == '__main__':
    unittest.main(verbosity=2)
