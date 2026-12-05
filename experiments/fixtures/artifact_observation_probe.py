"""A pathname and byte count do not bind measurements to a digest."""
import hashlib
import io
from pathlib import Path
import tempfile
import unittest
import wave


def sample(rate):
    buffer = io.BytesIO()
    with wave.open(buffer, 'wb') as out:
        out.setparams((1, 2, rate, 0, 'NONE', 'not compressed'))
        out.writeframes(b'\x00\x00' * 8)
    return buffer.getvalue()


def rate(data):
    with wave.open(io.BytesIO(data), 'rb') as stream:
        return stream.getframerate()


class ArtifactObservationTests(unittest.TestCase):
    def test_mutable_path_can_mix_measurement_and_digest(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'clip.wav'
            path.write_bytes(sample(8000))
            measured = rate(path.read_bytes())
            path.write_bytes(sample(16000))
            current = path.read_bytes()
            self.assertEqual(len(sample(8000)), len(current))
            self.assertNotEqual(measured, rate(current))
            self.assertNotEqual(hashlib.sha256(sample(8000)).digest(),
                                hashlib.sha256(current).digest())

    def test_measurement_and_digest_from_same_captured_bytes(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'clip.wav'
            path.write_bytes(sample(8000))
            captured = path.read_bytes()
            path.write_bytes(sample(16000))
            self.assertEqual(rate(captured), 8000)
            self.assertEqual(hashlib.sha256(captured).digest(),
                             hashlib.sha256(sample(8000)).digest())
            self.assertNotEqual(hashlib.sha256(captured).digest(),
                                hashlib.sha256(path.read_bytes()).digest())


if __name__ == '__main__':
    unittest.main()
