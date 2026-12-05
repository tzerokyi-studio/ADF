import sqlite3
import unittest
from page_trace import compare_pages


class PageTraceTests(unittest.TestCase):
    def test_composite_cursor_vs_timestamp_ties(self):
        with sqlite3.connect(':memory:') as db:
            db.execute('CREATE TABLE records(id TEXT PRIMARY KEY, ts INTEGER NOT NULL)')
            db.executemany('INSERT INTO records VALUES(?,?)', [('a',3),('b',3),('c',3),('d',2),('e',1)])
            expected = [x[0] for x in db.execute('SELECT id FROM records ORDER BY ts DESC,id DESC')]
            def collect(composite):
                pages, cursor, last = [], None, None
                while True:
                    where, args = '', ()
                    if last:
                        where, args = ('WHERE (ts,id)<(?,?)', (last[1],last[0])) if composite else ('WHERE ts<?', (last[1],))
                    rows = db.execute(f'SELECT id,ts FROM records {where} ORDER BY ts DESC,id DESC LIMIT 2', args).fetchall()
                    following = repr(rows[-1]) if rows else None
                    pages.append((cursor,following,[x[0] for x in rows]))
                    if not rows:
                        return pages
                    cursor, last = following, rows[-1]
            self.assertTrue(compare_pages(expected, collect(True))['exact'])
            bad = compare_pages(expected, collect(False))
            self.assertTrue(bad['terminal'])
            self.assertEqual(bad['missing'], ['a'])
            self.assertFalse(bad['exact'])

    def test_order_and_unfinished(self):
        self.assertFalse(compare_pages(['a','b'], [(None,'next',['a'])])['exact'])
        self.assertFalse(compare_pages([], [])['terminal'])
        self.assertTrue(compare_pages([], [(None,None,[])])['exact'])
        bad = compare_pages(['a','b'], [(None,None,['b','a','a','x'])])
        self.assertFalse(bad['order_matches'])
        self.assertEqual(bad['duplicates'], ['a'])
        self.assertEqual(bad['unexpected'], ['x'])

    def test_invalid_continuation(self):
        for pages in [[(None,'x',[]),('y',None,[])], [(None,'x',[]),('x','x',[])], [(None,None,[]),(None,None,[])]]:
            with self.subTest(pages=pages), self.assertRaises(ValueError):
                compare_pages([], pages)

    def test_live_cursor_is_not_frozen_snapshot(self):
        with sqlite3.connect(':memory:') as db:
            db.execute('CREATE TABLE records(id TEXT PRIMARY KEY, ts INTEGER)')
            db.executemany('INSERT INTO records VALUES(?,?)',[('a',3),('b',2),('c',1)])
            first = db.execute('SELECT id,ts FROM records ORDER BY ts DESC LIMIT 1').fetchone()
            db.execute('UPDATE records SET ts=4 WHERE id=?', ('b',))
            rest = db.execute('SELECT id FROM records WHERE ts<? ORDER BY ts DESC', (first[1],)).fetchall()
            r = compare_pages(['a','b','c'], [(None,'a',[first[0]]),('a',None,[x[0] for x in rest])])
            self.assertEqual(r['missing'], ['b'])
            self.assertFalse(r['exact'])


if __name__ == '__main__':
    unittest.main()
