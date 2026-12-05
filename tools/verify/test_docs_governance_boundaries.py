"""Independent boundary probes for the preserved ECC audit implementation."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).with_name('docs_governance') / 'audit_docs.py'


class DocsGovernanceBoundaries(unittest.TestCase):
    def audit(self, files, scope, expected, marker, setup=None):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name, content in files.items():
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(content, encoding='utf-8')
            if setup:
                setup(root)
            result = subprocess.run([sys.executable, str(TOOL), '--root', tmp, '--scope', scope],
                                    capture_output=True, text=True, timeout=10)
            self.assertEqual(result.returncode, expected, result.stdout + result.stderr)
            self.assertIn(marker, result.stdout + result.stderr)

    def test_resurrection(self):
        self.audit({'PROJECT_STATUS.md': '## Deletion Zone\n- `src/old.py`\n',
                    'src/old.py': 'pass\n'}, 'spine', 1, 'Deletion-zone target has been recreated')

    def test_valid_adr_chain(self):
        self.audit({'docs/adr/README.md': '[one](001-first.md) [two](002-second.md)\n',
                    'docs/adr/001-first.md': '# ADR-001 First\nStatus: superseded by ADR-002\n',
                    'docs/adr/002-second.md': '# ADR-002 Second\nStatus: accepted\n'},
                   'adr', 0, 'ADR index covers all 2')

    def test_missing_adr_successor(self):
        self.audit({'docs/adr/README.md': '[one](001-first.md)\n',
                    'docs/adr/001-first.md': '# ADR-001 First\nStatus: superseded by ADR-002\n'},
                   'adr', 1, 'ADR inline successor does not exist')

    def test_missing_test_id(self):
        self.audit({'README.md': 'See TEST-ABC.\n', 'TESTS.md': 'TEST-XYZ\n'},
                   'artifacts', 1, 'TEST-IDs are missing')

    def test_orphan_warning(self):
        self.audit({'docs/unused.md': '# Unused\n'}, 'artifacts', 0, 'Possible orphan documents')

    def test_invalid_utf8(self):
        self.audit({}, 'artifacts', 1, 'Cannot read',
                   lambda root: (root / 'invalid.md').write_bytes(b'\xff'))

    def test_external_symlink(self):
        with tempfile.TemporaryDirectory() as outside:
            target = Path(outside) / 'external.md'
            target.write_text('# External\n', encoding='utf-8')
            def setup(root):
                try:
                    (root / 'external.md').symlink_to(target)
                except (OSError, NotImplementedError) as exc:
                    self.skipTest(str(exc))
            self.audit({}, 'artifacts', 1, 'Markdown source resolves outside', setup)


if __name__ == '__main__':
    unittest.main()
