import tempfile
from pathlib import Path
from unittest import TestCase, main
from unittest.mock import Mock


def write(path, value, writer):
    writer(path, value)


def real_writer(path, value):
    path.write_text(value, encoding='utf-8')


def broken_writer(path, value):
    pass


class MockBoundaryProbe(TestCase):
    def test_mock_does_not_observe_actual_persistence(self):
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp) / 'result.txt'
            for implementation in (real_writer, broken_writer):
                fake = Mock(spec=implementation)
                write(target, 'saved', fake)
                fake.assert_called_once_with(target, 'saved')
                self.assertFalse(target.exists())
            write(target, 'saved', broken_writer)
            self.assertFalse(target.exists())
            write(target, 'saved', real_writer)
            self.assertEqual(target.read_text(encoding='utf-8'), 'saved')


if __name__ == '__main__':
    main(verbosity=2)
