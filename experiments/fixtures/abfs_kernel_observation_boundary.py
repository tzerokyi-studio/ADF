"""Native SQLite and filesystem boundary probes; no CASFS mount required."""
from pathlib import Path
import sqlite3
import tempfile
from abfs_ninja_tree_comparison import ROOT
import sys
sys.path.insert(0,str(ROOT/'tools/transform'))
from file_dependency import read_dependency
from content_cache import cached_observed_bytes
from keyed_rows import compare_keyed_rows


def main():
    with tempfile.TemporaryDirectory() as tmp:
        p=Path(tmp)
        tree=p/'tree'
        tree.mkdir()
        def read(key):
            return read_dependency(tree,key)
        def compute(source,config,reader):
            return b'absent' if reader('exists:entry') is None else b'present'
        def cached():
            return cached_observed_bytes(p/'cache.db',b'input','presence@1',b'',read,compute,
                                         complete=True)
        assert cached()==(b'absent',False)
        assert cached()==(b'absent',True)
        (tree/'entry').write_bytes(b'')
        assert cached()==(b'present',False)
        assert cached()==(b'present',True)
        (tree/'entry').unlink()
        assert cached()==(b'absent',True)
        print('ABFS_NATIVE_NEGATIVE_CACHE_REVALIDATION PASS')

        db=p/'inventory.db'
        reader=sqlite3.connect(db,isolation_level=None)
        writer=sqlite3.connect(db,isolation_level=None)
        try:
            assert writer.execute('PRAGMA journal_mode=WAL').fetchone()[0]=='wal'
            writer.execute('CREATE TABLE entries(name TEXT PRIMARY KEY)')
            writer.executemany('INSERT INTO entries VALUES(?)',[(x,) for x in ('a','b','c','d')])
            def page(offset):
                return reader.execute('SELECT name,1 FROM entries ORDER BY name LIMIT 2 OFFSET ?',(offset,)).fetchall()
            expected=page(0)+page(2)
            first=page(0)
            writer.execute("DELETE FROM entries WHERE name='a'")
            broken=first+page(2)
            assert compare_keyed_rows(expected,broken)['missing']==['c']
            writer.execute("INSERT INTO entries VALUES('a')")
            reader.execute('BEGIN')
            first=page(0)
            writer.execute("DELETE FROM entries WHERE name='a'")
            consistent=first+page(2)
            reader.execute('COMMIT')
            delta=compare_keyed_rows(expected,consistent)
            assert not any(delta[k] for k in ('missing','unexpected','changed'))
            assert compare_keyed_rows(expected,page(0)+page(2))['missing']==['a']
        finally:
            reader.close()
            writer.close()
        print('ABFS_NATIVE_ORDINAL_CURSOR_SNAPSHOT PASS')


if __name__=='__main__':
    main()
