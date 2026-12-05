import unittest
import warnings
from hashlib import sha256
from io import BytesIO
from unittest.mock import patch
from zipfile import ZipFile, ZipInfo, ZIP_STORED, ZIP_DEFLATED, ZIP_BZIP2, BadZipFile
from zip_members import observe


def archive(rows, method=ZIP_STORED):
    buf = BytesIO()
    with warnings.catch_warnings():
        warnings.simplefilter('ignore', UserWarning)
        with ZipFile(buf, 'w', compression=method) as z:
            for name, data in rows:
                z.writestr(name, data)
    return buf.getvalue()


class ZipMembersTests(unittest.TestCase):
    def test_duplicate_names_not_collapsed(self):
        wire = archive([('x', b'first'), ('x', b'last')])
        with ZipFile(BytesIO(wire)) as z:
            self.assertEqual(z.read('x'), b'last')
        r = observe(wire)
        self.assertEqual([m['name'] for m in r['members']], ['x', 'x'])
        self.assertEqual([m['sha256'] for m in r['members']], [sha256(x).hexdigest() for x in (b'first', b'last')])
        self.assertTrue(r['payloads_complete'])

    def test_wire_identity_and_compression(self):
        rows = [('a', b'abc'*100)]
        a, b = [observe(archive(rows, m)) for m in (ZIP_STORED, ZIP_DEFLATED)]
        self.assertNotEqual(a['wire_sha256'], b['wire_sha256'])
        self.assertEqual(a['members'][0]['sha256'], b['members'][0]['sha256'])

    def test_unsupported_method(self):
        r = observe(archive([('x', b'abc')], ZIP_BZIP2))
        self.assertFalse(r['payloads_complete'])
        self.assertIsNone(r['members'][0]['sha256'])

    def test_corrupt_payload(self):
        wire = archive([('x', b'unique-payload')])
        bad = wire.replace(b'unique-payload', b'broken-payload', 1)
        self.assertFalse(observe(bad)['payloads_complete'])

    def test_corrupt_deflate(self):
        wire = bytearray(archive([("x", b"abc"*100)], ZIP_DEFLATED))
        wire[31] = 255
        self.assertFalse(observe(bytes(wire))["payloads_complete"])

    def test_symlink_attributes_observed(self):
        i = ZipInfo('link')
        i.create_system = 3
        i.external_attr = 0o120777 << 16
        r = observe(archive([(i, b'elsewhere')]))['members'][0]
        self.assertEqual(r['attributes'] >> 16, 0o120777)
        self.assertEqual(r['sha256'], sha256(b'elsewhere').hexdigest())

    def test_path_is_data(self):
        r = observe(archive([('../example', b'x'), ('folder/', b'')]))
        self.assertEqual([m['name'] for m in r['members']], ['../example', 'folder/'])

    def test_budgets(self):
        wire = archive([('a', b'abc'), ('b', b'def')])
        for name, limit in [('MAX_WIRE', 1), ('MAX_DECODED', 5), ('MAX_ENTRIES', 1)]:
            with patch('zip_members.'+name, limit), self.assertRaises(ValueError):
                observe(wire)

    def test_empty_and_invalid(self):
        self.assertTrue(observe(archive([]))['payloads_complete'])
        with self.assertRaises(BadZipFile):
            observe(b'not zip')
        with self.assertRaises(ValueError):
            observe('not bytes')
