import shutil
import tempfile
import unittest
from pathlib import Path


class UninstallScopeProbe(unittest.TestCase):
    def test_directory_is_not_ownership(self):
        with tempfile.TemporaryDirectory() as root:
            for scoped in (False, True):
                target = Path(root) / str(scoped)
                target.mkdir()
                (target / 'app.bin').write_bytes(b'installed')
                (target / 'user-project.txt').write_bytes(b'user data')
                if scoped:
                    (target / 'app.bin').unlink()
                else:
                    shutil.rmtree(target)
                self.assertFalse((target / 'app.bin').exists())
                if scoped:
                    self.assertEqual((target / 'user-project.txt').read_bytes(), b'user data')
                else:
                    self.assertFalse((target / 'user-project.txt').exists())


if __name__ == '__main__':
    unittest.main(verbosity=2)
