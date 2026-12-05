import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from git_delta import git_reader


class GitReaderEnvironmentTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name).resolve()
        self.env = {key: value for key, value in os.environ.items()
                    if not key.upper().startswith('GIT_')}
        for name in ('a', 'b'):
            repo = self.root / name
            repo.mkdir()
            self.git(repo, 'init', '-q')
            self.git(repo, 'config', 'user.name', 'Fixture')
            self.git(repo, 'config', 'user.email', 'fixture@example.invalid')
            (repo / 'file').write_text(name)
            self.git(repo, 'add', 'file')
            self.git(repo, 'commit', '-qm', 'fixture')

    def git(self, repo, *args):
        return subprocess.check_output(['git', '-C', str(repo), *args], env=self.env).strip()

    def test_inherited_git_routing_does_not_redirect(self):
        a, b = self.root / 'a', self.root / 'b'
        expected = self.git(a, 'rev-parse', 'HEAD')
        redirected = self.git(b, 'rev-parse', 'HEAD')
        self.assertNotEqual(expected, redirected)
        poison = {'GIT_DIR': str(b / '.git'), 'GIT_WORK_TREE': str(b),
                  'GIT_INDEX_FILE': str(b / '.git' / 'index')}
        with patch.dict(os.environ, poison):
            root, read = git_reader(a)
            self.assertEqual(root, a)
            self.assertEqual(read('rev-parse', 'HEAD').strip(), expected)
            self.assertEqual(os.environ['GIT_DIR'], poison['GIT_DIR'])

    def test_replacement_objects_do_not_change_observed_content(self):
        a = self.root / 'a'
        original = self.git(a, 'rev-parse', 'HEAD:file')
        (a / 'file').write_text('replacement')
        replacement = self.git(a, 'hash-object', '-w', 'file')
        self.git(a, 'replace', original.decode(), replacement.decode())
        self.assertEqual(self.git(a, 'cat-file', 'blob', original.decode()), b'replacement')
        _, read = git_reader(a)
        self.assertEqual(read('cat-file', 'blob', original.decode()), b'a')


if __name__ == '__main__':
    unittest.main()
