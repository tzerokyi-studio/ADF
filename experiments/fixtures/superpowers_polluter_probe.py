"""Bounded Superpowers polluter effect: native state check + existing snapshot observer.
No upstream execution, generic runner, automatic diagnosis, or production dependency.
"""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools" / "verify"))
from git_delta import observe_snapshot_change

MARK = "pollution.marker"
CASES = {
    "clean": "pass",
    "write": "from pathlib import Path; Path('pollution.marker').write_text('x')",
    "fail": "raise SystemExit(4)",
    "write_fail": "from pathlib import Path; Path('pollution.marker').write_text('x'); raise SystemExit(4)",
    "prepare": "from pathlib import Path; Path('prerequisite').write_text('x')",
    "dependent": "from pathlib import Path; Path('prerequisite').exists() and Path('pollution.marker').write_text('x')",
}


def observe(root, ordered):
    """Fixture-only observation: first absent->present event, preserving actual exit.
    A failed command or empty/unavailable baseline is not a clean result.
    """
    if (root / MARK).exists() or not ordered:
        return "UNKNOWN", []
    observations = []
    with tempfile.TemporaryDirectory() as scratch:
        before = Path(scratch) / "before"
        for label in ordered:
            shutil.copytree(root, before)
            result = subprocess.run(
                [sys.executable, "-I", "-B", "-c", CASES[label]],
                cwd=root, capture_output=True, timeout=5, check=False,
            )
            delta = observe_snapshot_change(before, root)
            appeared = (root / MARK).exists()
            if appeared != (MARK in delta.changed_paths):
                raise AssertionError("direct marker and snapshot disagree")
            observations.append((label, result.returncode, appeared, delta.changed_paths))
            shutil.rmtree(before)
            if result.returncode != 0:
                return "UNKNOWN", observations
            if appeared:
                return "FOUND_TRANSITION", observations
    return "ABSENT_IN_OBSERVED_SEQUENCE", observations


class PolluterProof(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def test_first_observed_transition(self):
        status, rows = observe(self.root, ["clean", "write", "clean"])
        self.assertEqual(status, "FOUND_TRANSITION")
        self.assertEqual(rows, [("clean", 0, False, ()), ("write", 0, True, (MARK,))])

    def test_clean_sequence(self):
        self.assertEqual(observe(self.root, ["clean"]),
                         ("ABSENT_IN_OBSERVED_SEQUENCE", [("clean", 0, False, ())]))

    def test_preexisting_and_empty_are_unknown(self):
        self.assertEqual(observe(self.root, []), ("UNKNOWN", []))
        (self.root / MARK).write_text("already there")
        self.assertEqual(observe(self.root, ["clean"]), ("UNKNOWN", []))

    def test_failed_command_is_not_clean(self):
        self.assertEqual(observe(self.root, ["fail", "write"]),
                         ("UNKNOWN", [("fail", 4, False, ())]))

    def test_failed_command_side_effect_is_retained(self):
        self.assertEqual(observe(self.root, ["write_fail"]),
                         ("UNKNOWN", [("write_fail", 4, True, (MARK,))]))

    def test_ordered_transition_does_not_prove_independent_cause(self):
        status, rows = observe(self.root, ["prepare", "dependent"])
        self.assertEqual(status, "FOUND_TRANSITION")
        self.assertEqual(rows[0], ("prepare", 0, False, ("prerequisite",)))
        self.assertEqual(rows[1], ("dependent", 0, True, (MARK,)))
        with tempfile.TemporaryDirectory() as clean:
            self.assertEqual(observe(Path(clean), ["dependent"]),
                             ("ABSENT_IN_OBSERVED_SEQUENCE", [("dependent", 0, False, ())]))


if __name__ == "__main__":
    unittest.main(verbosity=2)
