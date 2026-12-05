from pathlib import Path
import tempfile
import unittest

from file_effects import input_origins


class InputOriginTests(unittest.TestCase):
    def test_real_file_read_before_and_after_replacement(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/'f'
            path.write_bytes(b'initial')
            events=[]
            self.assertEqual(path.read_bytes(),b'initial')
            events.append(('read','f'))
            path.write_bytes(b'produced')
            events.append(('replace','f'))
            self.assertEqual(path.read_bytes(),b'produced')
            events.append(('read','f'))
            result=input_origins(events,complete=True)
            self.assertEqual(result,dict(raw_reads=['f'],external_reads=['f'],
                self_reads=['f'],state='PROJECTED'))

    def test_proven_subtree_vs_sibling_and_ambiguous_write(self):
        events=[('replace-tree','a'),('read','a/x'),('read','ab/x'),
                ('write','a/x'),('read','a/y'),('replace','f'),('read','f')]
        result=input_origins(events,complete=True)
        self.assertEqual(result['self_reads'],['a/x','f'])
        self.assertEqual(result['external_reads'],['a/y','ab/x'])
        self.assertEqual(input_origins(events,complete=False)['state'],'UNKNOWN')
        self.assertIsNone(input_origins(events,complete=False)['self_reads'])

    def test_ordinary_write_does_not_establish_independence(self):
        result=input_origins([('write','f'),('read','f')],complete=True)
        self.assertEqual(result['external_reads'],['f'])
        self.assertEqual(result['self_reads'],[])
        with self.assertRaises(ValueError):
            input_origins([('read','../x')],complete=True)
