"""Synthetic archive: privacy and citation support are separate predicates.
No real transcript, generic scrubber, publication, or semantic claim grader.
"""
import io
import json
from pathlib import Path
import sys
import unittest
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools' / 'verify'))
from keyed_rows import compare_keyed_rows

MARK = 'fixture-private@example.invalid'
EXPECTED = [('session-a:L2', 'test', 'exit=0', '<EMAIL-1>'),
            ('session-a:L3', 'test', 'exit=4', '<EMAIL-1>')]
CLAIMS = {'first': 'session-a:L2', 'second': 'session-a:L3'}


def archive(rows=EXPECTED, refs=CLAIMS, extra=None):
    stream = io.BytesIO()
    with zipfile.ZipFile(stream, 'w') as out:
        out.writestr('transcript.json', json.dumps(rows))
        out.writestr('report.json', json.dumps(refs))
        if extra is not None:
            out.writestr('extra.txt', extra)
    return stream.getvalue()


def observe(data):
    with zipfile.ZipFile(io.BytesIO(data)) as bundle:
        names = bundle.namelist()
        if len(names) != len(set(names)):
            return 'UNKNOWN', 'UNKNOWN'
        contents = {name: bundle.read(name) for name in names}
    privacy = 'FAIL' if any(MARK in n or MARK.encode() in b
                            for n, b in contents.items()) else 'PASS'
    if set(contents) != {'transcript.json', 'report.json'}:
        return privacy, 'UNKNOWN'
    rows = json.loads(contents['transcript.json'])
    refs = json.loads(contents['report.json'])
    try:
        if not all(type(row) is list and len(row) == 4 for row in rows):
            return privacy, 'UNKNOWN'
        diff = compare_keyed_rows([r[:3] for r in EXPECTED], [r[:3] for r in rows])
    except (TypeError, ValueError):
        return privacy, 'UNKNOWN'
    if refs != CLAIMS or any(diff[k] for k in ('missing', 'unexpected', 'changed')):
        return privacy, 'FAIL'
    return privacy, 'PASS'


class PortableEvidenceProof(unittest.TestCase):
    def test_scrubbed_supported_archive(self):
        self.assertEqual(observe(archive()), ('PASS', 'PASS'))

    def test_leak_can_preserve_support(self):
        rows = [(r[0], r[1], r[2], MARK) for r in EXPECTED]
        self.assertEqual(observe(archive(rows)), ('FAIL', 'PASS'))

    def test_clean_archive_can_lose_support(self):
        self.assertEqual(observe(archive(EXPECTED[:1])), ('PASS', 'FAIL'))

    def test_existing_anchor_with_wrong_result(self):
        rows = [EXPECTED[0], ('session-a:L3', 'test', 'exit=0', '<EMAIL-1>')]
        self.assertEqual(observe(archive(rows)), ('PASS', 'FAIL'))

    def test_wrong_citation_existing_line(self):
        self.assertEqual(observe(archive(refs={'first': 'session-a:L3',
                                               'second': 'session-a:L2'})), ('PASS', 'FAIL'))

    def test_extra_archived_content_is_scanned(self):
        self.assertEqual(observe(archive(extra=MARK)), ('FAIL', 'UNKNOWN'))

    def test_duplicate_evidence_identity_is_unknown(self):
        self.assertEqual(observe(archive([*EXPECTED, EXPECTED[0]])), ('PASS', 'UNKNOWN'))


if __name__ == '__main__':
    unittest.main(verbosity=2)
