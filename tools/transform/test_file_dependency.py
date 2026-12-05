import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from content_cache import cached_observed_bytes
from file_dependency import read_dependency, prefetch_candidates


class FileDependencyTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name) / 'tree'
        self.root.mkdir()
        self.db = Path(tmp.name) / 'cache.db'
        self.file = self.root / 'a'
        self.file.write_bytes(b'one')
        self.file.chmod(0o644)

    def cached(self, identity):
        def transform(source, config, read):
            value = read(identity)
            return b'MISSING' if value is None else b'PRESENT:' + value
        return cached_observed_bytes(self.db, b'', 'projection@1', identity.encode(),
            lambda name: read_dependency(self.root, name), transform, complete=True)

    def test_exists_vs_file_content_and_permissions(self):
        self.assertEqual(self.cached('exists:a'), (b'PRESENT:present', False))
        self.assertFalse(self.cached('file:a')[1])
        self.file.write_bytes(b'two')
        self.assertTrue(self.cached('exists:a')[1])
        value, hit = self.cached('file:a')
        self.assertFalse(hit)
        self.assertEqual(value, b'PRESENT:' + (0o644).to_bytes(4,'big') + b'two')
        self.file.chmod(0o755)
        self.assertFalse(self.cached('file:a')[1])
        self.assertTrue(self.cached('exists:a')[1])
        self.file.unlink()
        self.assertEqual(self.cached('exists:a'), (b'MISSING', False))
        self.assertEqual(self.cached('file:a'), (b'MISSING', False))
        self.file.write_bytes(b'')
        self.assertFalse(self.cached('file:a')[1])

    def test_directory_name_set_not_child_content(self):
        d = self.root / 'd'
        d.mkdir()
        (d/'z').write_bytes(b'z')
        (d/'a').write_bytes(b'a')
        self.assertEqual(self.cached('names:d'), (b'PRESENT:a\0z', False))
        (d/'a').write_bytes(b'changed')
        self.assertTrue(self.cached('names:d')[1])
        (d/'z').rename(d/'b')
        self.assertEqual(self.cached('names:d'), (b'PRESENT:a\0b', False))
        (d/'a').unlink()
        self.assertEqual(self.cached('names:d'), (b'PRESENT:b', False))

    def test_link_target_without_following_and_scope(self):
        link = self.root / 'link'
        link.symlink_to('../outside')
        self.assertEqual(self.cached('link:link'), (b'PRESENT:../outside', False))
        self.assertTrue(self.cached('link:link')[1])
        with self.assertRaises(OSError):
            self.cached('file:link')
        with self.assertRaises(OSError):
            read_dependency(self.root, 'exists:link/child')
        link.unlink()
        link.symlink_to('a')
        self.assertEqual(self.cached('link:link'), (b'PRESENT:a', False))
        self.file.write_bytes(b'changed')
        self.assertTrue(self.cached('link:link')[1])
        for identity in ('file:../outside', 'file:/a', 'file:a//b', 'file:a/./b', 'file:a/../b', 'unknown:a'):
            with self.assertRaises(ValueError):
                read_dependency(self.root, identity)

    def test_missing_wrong_type_inaccessible_and_limits(self):
        self.assertIsNone(read_dependency(self.root, 'file:missing/child'))
        with self.assertRaises(OSError):
            read_dependency(self.root, 'names:a')
        with patch('pathlib.Path.lstat', side_effect=PermissionError('denied')):
            with self.assertRaises(PermissionError):
                read_dependency(self.root, 'exists:a')
        with patch('file_dependency._LIMIT', 1):
            with self.assertRaises(OSError):
                read_dependency(self.root, 'file:a')
        d = self.root / 'd'
        d.mkdir()
        (d/'a').touch()
        (d/'b').touch()
        with patch('file_dependency._MAX_NAMES', 1):
            with self.assertRaises(OSError):
                read_dependency(self.root, 'names:d')
        if hasattr(os, 'mkfifo'):
            os.mkfifo(self.root/'fifo')
            with self.assertRaises(OSError):
                read_dependency(self.root, 'file:fifo')


    def test_followed_chain_invalidation(self):
        (self.root/'b').write_bytes(b'one')
        (self.root/'b').chmod(0o644)
        (self.root/'middle').symlink_to('a')
        (self.root/'alias').symlink_to('middle')
        first,hit=self.cached('follow-file:alias')
        self.assertFalse(hit)
        self.assertEqual(self.cached('follow-file:alias'),(first,True))
        (self.root/'middle').unlink()
        (self.root/'middle').symlink_to('b')
        second,hit=self.cached('follow-file:alias')
        self.assertFalse(hit)
        self.assertNotEqual(first,second)
        (self.root/'b').write_bytes(b'two')
        self.assertFalse(self.cached('follow-file:alias')[1])
        (self.root/'b').chmod(0o755)
        self.assertFalse(self.cached('follow-file:alias')[1])
        (self.root/'middle').unlink()
        (self.root/'middle').symlink_to('./b')
        self.assertFalse(self.cached('follow-file:alias')[1])

    def test_followed_relative_directory_and_dotdot(self):
        from file_dependency import resolve_file_links
        (self.root/'d').mkdir()
        (self.root/'d'/'up').symlink_to('../a')
        (self.root/'dirlink').symlink_to('d')
        self.assertEqual(resolve_file_links(self.root,'dirlink/up'),
                         ('a',((b'dirlink',b'd'),(b'd/up',b'../a'))))
        self.assertEqual((self.root/'dirlink/up').read_bytes(),b'one')
        self.assertFalse(self.cached('follow-file:dirlink/up')[1])
        (self.root/'d'/'nest').mkdir()
        (self.root/'d'/'nested').symlink_to('nest')
        (self.root/'parent').symlink_to('d/nested/../../a')
        self.assertEqual(resolve_file_links(self.root,'parent')[0],'a')

    def test_followed_reject_escape_broken_cycle_and_type(self):
        from file_dependency import resolve_file_links
        for name,target in [('escape','../outside'),('absolute','/etc/passwd'),
                            ('broken','missing'),('cycle','cycle'),
                            ('nondir','a/../a'),('dotfile','a/.'),
                            ('trailing','a/'),('dir','.')]:
            (self.root/name).symlink_to(target)
            with self.subTest(name=name),self.assertRaises(OSError):
                self.cached('follow-file:'+name)
        with self.assertRaises(ValueError):
            resolve_file_links(self.root,'../outside')
        with self.assertRaises(OSError):
            read_dependency(self.root,'file:escape')
        with patch('file_dependency._LIMIT',8):
            with self.assertRaises(OSError):
                self.cached('follow-file:a')


    def test_prefetch_clean_unique_and_excluded(self):
        rows=[('z','file',None,False,'a'),('a','file',None,False,'a'),
              ('b','file',None,True,'b'),('c','directory',True,None,None),
              ('c/f','file',None,False,'c'),('d','directory',False,None,None),
              ('d/l','symlink',None,False,'d')]
        self.assertEqual(prefetch_candidates(rows,complete=True),
                         dict(state='READY',objects=['a','d'],unknown=[]))

    def test_prefetch_unknown_never_eligible(self):
        rows=[('a','directory',None,None,None),('a/f','file',None,False,'x'),
              ('b','file',None,None,'b'),('c','file',None,False,None),
              ('d','file',None,False,'d')]
        self.assertEqual(prefetch_candidates(rows,complete=True),
                         dict(state='PARTIAL',objects=['d'],unknown=['a','b','c']))
        self.assertEqual(prefetch_candidates([rows[-1]],complete=False)['state'],'PARTIAL')
        with self.assertRaises(ValueError):
            prefetch_candidates([('missing/f','file',None,False,'a')],complete=True)
        with self.assertRaises(ValueError):
            prefetch_candidates([rows[-1],rows[-1]],complete=True)
