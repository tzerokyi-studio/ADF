import os
from pathlib import Path
import shutil
import tempfile
import unittest

from file_effects import surviving_outputs, select_accesses, triage_build_change


class OutputTrackingTests(unittest.TestCase):
    def test_native_subtree_rename_and_removal(self):
        events = [
            ('add','a','directory'), ('add','a/sub','directory'),
            ('add','a/sub/file','file'), ('add','a/link','symlink'),
            ('rename','a','b'), ('remove','b/sub',None), ('add','b/f','file'),
            ('rename','b/f','b/g'), ('add','b/empty','directory'),
        ]
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for op,p,arg in events:
                path = root/p
                if op == 'add':
                    if arg == 'directory':
                        path.mkdir()
                    elif arg == 'file':
                        path.write_bytes(b'fixture')
                    else:
                        path.symlink_to('missing')
                elif op == 'remove':
                    shutil.rmtree(path) if path.is_dir() else path.unlink()
                else:
                    path.rename(root/arg)
            actual = {}
            for directory, dirs, names in os.walk(root,followlinks=False):
                for name in dirs+names:
                    path = Path(directory)/name
                    actual[path.relative_to(root).as_posix()] = (
                        'symlink' if path.is_symlink() else
                        'directory' if path.is_dir() else 'file')
            self.assertEqual(surviving_outputs(events,complete=True)['outputs'],actual)
            self.assertEqual(actual,{'b':'directory','b/link':'symlink',
                                    'b/g':'file','b/empty':'directory'})

    def test_replace_leaf_and_transient_outputs(self):
        events = [('add','a','file'),('add','b','file'),('rename','a','b'),
                  ('add','scratch','file'),('remove','scratch',None)]
        self.assertEqual(surviving_outputs(events,complete=True)['outputs'],{'b':'file'})
        self.assertEqual(surviving_outputs(events,complete=False),
                         {'state':'UNKNOWN','outputs':None})

    def test_invalid_and_ambiguous_journals(self):
        cases = [
            [('add','missing/child','file')],
            [('add','a','file'),('add','a/b','file')],
            [('rename','missing','a')],
            [('add','a','directory'),('rename','a','a')],
            [('add','a','directory'),('add','a/b','directory'),('rename','a','a/b')],
            [('add','a','file'),('add','b','directory'),('rename','a','b')],
            [('add','../escape','file')],
            [('remove','missing',None)],
            [('add','a','unknown')],
        ]
        for events in cases:
            with self.subTest(events=events), self.assertRaises(ValueError):
                surviving_outputs(events,complete=True)
        with self.assertRaises(ValueError):
            surviving_outputs([],complete=1)


    def test_access_provenance_partial_and_selectors(self):
        rows=[('r1','s1','read','a','hidden'),('r1','s1','write','a','target'),
              ('r2','s2','read','b','hidden'),('r2','s2','delete','a',None)]
        result=select_accesses(rows,paths=['a'],roles=['hidden'],
                               directions=['read','delete'],complete=False)
        self.assertEqual(result,dict(state='UNKNOWN',matches=[rows[0],rows[2],rows[3]]))
        self.assertEqual(select_accesses(rows,paths=['missing'],roles=[],
                         directions=['read'],complete=True),dict(state='OBSERVED',matches=[]))
        with self.assertRaises(ValueError):
            select_accesses(rows+[('r','s','delete','x','hidden')],paths=['a'],roles=[],
                            directions=['read'],complete=True)

    def test_upstream_association_never_hides_mixed_or_unknown(self):
        def check(inputs,producers,**kw):
            return triage_build_change(output_changed=True,input_added=False,input_removed=False,
                        changed_inputs=inputs,producer_changes=producers,complete=True,**kw)
        self.assertEqual(check(['a'],{'a':True})['state'],'UPSTREAM_ASSOCIATED')
        self.assertEqual(check(['a','b'],{'a':True,'b':False})['state'],'REVIEW')
        self.assertEqual(check(['b','a'],{'a':True,'b':False})['state'],'REVIEW')
        self.assertEqual(check(['a','b'],{'a':True})['state'],'UNKNOWN')
        self.assertEqual(check([], {})['state'],'REVIEW')
        self.assertEqual(triage_build_change(output_changed=True,input_added=True,input_removed=False,
                         changed_inputs=['a'],producer_changes={'a':True},complete=False)['state'],'UNKNOWN')
