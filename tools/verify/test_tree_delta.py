import hashlib
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch

from git_delta import snapshot_files, observe_typed_snapshots
from tree_delta import compare_trees, encode_manifest


def digest(data):
    return hashlib.sha256(data).hexdigest()


class TreeDeltaTests(unittest.TestCase):
    def setUp(self):
        self.objects = {}
        self.reads = []

    def put(self, rows):
        raw = encode_manifest(rows)
        oid = digest(raw)
        self.objects[oid] = raw
        return oid

    def read(self, oid):
        self.reads.append(oid)
        return self.objects[oid]

    def build(self, root):
        entries = snapshot_files(root,typed=True)
        def tree(prefix):
            rows = []
            for p,(kind,oid,mode) in entries.items():
                parent,_,name = p.rpartition('/')
                if parent == prefix:
                    rows.append([name,kind,mode,tree(p) if kind=='directory' else oid])
            return self.put(rows)
        return tree('')

    def test_native_flat_oracle_and_pruned_branches(self):
        with tempfile.TemporaryDirectory() as tmp:
            a,b = Path(tmp)/'a',Path(tmp)/'b'
            a.mkdir()
            for branch in ('same','edit','delete'):
                (a/branch).mkdir()
                (a/branch/'f').write_bytes(branch.encode())
            (a/'link').symlink_to('same')
            shutil.copytree(a,b,symlinks=True)
            (b/'edit'/'f').write_bytes(b'changed')
            (b/'edit').chmod(0o700 if (a/'edit').stat().st_mode & 0o777 != 0o700 else 0o755)
            shutil.rmtree(b/'delete')
            (b/'empty').mkdir()
            (b/'link').unlink()
            (b/'link').symlink_to('edit')
            x,y=self.build(a),self.build(b)
            unchanged = self.build(a/'same')
            want=observe_typed_snapshots(a,b)
            got=compare_trees(x,y,self.read)
            for k in ('missing','unexpected','changed','changed_paths'):
                self.assertEqual(got[k],want[k])
            self.assertNotIn(unchanged,self.reads)
            self.assertEqual(len(self.reads),len(set(self.reads)))
            self.assertEqual(got['manifest_reads'],len(self.reads))

    def test_equal_root_needs_no_read_and_not_availability(self):
        oid=digest(b'unavailable')
        self.assertEqual(compare_trees(oid,oid,self.read)['manifest_reads'],0)
        self.assertEqual(self.reads,[])

    def test_shared_tree_fetched_once_and_path_multiplicity(self):
        child=self.put([['f','file',0o644,digest(b'f')]])
        before=self.put([])
        after=self.put([['a','directory',0o755,child],['b','directory',0o755,child]])
        result=compare_trees(before,after,self.read)
        self.assertEqual(result['unexpected'],['a','a/f','b','b/f'])
        self.assertEqual(self.reads.count(child),1)

    def test_mode_only_and_type_replacement(self):
        child=self.put([['f','file',0o644,digest(b'f')]])
        before=self.put([['d','directory',0o755,child],['x','directory',0o755,child]])
        after=self.put([['d','directory',0o700,child],['x','file',0o644,digest(b'x')]])
        result=compare_trees(before,after,self.read)
        self.assertEqual(result['changed'],['d','x'])
        self.assertEqual(result['missing'],['x/f'])
        self.assertEqual(self.reads.count(child),1)

    def test_fail_closed_on_missing_corrupt_or_noncanonical(self):
        a=self.put([])
        b=self.put([['f','file',0o644,digest(b'f')]])
        with self.assertRaises(KeyError):
            compare_trees(a,digest(b'missing'),self.read)
        self.objects[b]=b'[]'
        with self.assertRaises(ValueError):
            compare_trees(a,b,self.read)
        bad=b'[ ]'
        self.objects[digest(bad)]=bad
        with self.assertRaises(ValueError):
            compare_trees(a,digest(bad),self.read)

    def test_invalid_names_and_limits(self):
        for rows in ([['../a','file',0o644,digest(b'f')]],
                     [['a','file',True,digest(b'f')]],
                     [['a','symlink',0,digest(b'f')]],
                     [['a','file',0o644,digest(b'f')]]*2):
            with self.assertRaises(ValueError):
                encode_manifest(rows)
        a=self.put([])
        b=self.put([['a','directory',0o755,a]])
        with patch('tree_delta.MAX_READS',1),self.assertRaises(ValueError):
            compare_trees(a,b,self.read)
        with patch('tree_delta.MAX_DEPTH',0),self.assertRaises(ValueError):
            compare_trees(a,b,self.read)
        with patch('tree_delta.MAX_TOTAL',1),self.assertRaises(ValueError):
            compare_trees(a,b,self.read)
