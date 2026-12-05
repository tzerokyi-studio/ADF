"""Scoped search-to-clip composition, not an ASR or semantic search engine."""
import hashlib
import sqlite3
import unittest
from contextlib import closing
from pathlib import Path
from tempfile import TemporaryDirectory
from ffmpeg_keep import keep_filters
from timebase import keep_plan
from test_provider_paths import ff, frames, samples
from test_timebase import assert_clock


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def search(conn, source, phrase):
    if not isinstance(phrase, str) or not phrase.strip():
        raise ValueError('nonempty phrase required')
    query = '"' + phrase.replace('"', '""') + '"'
    return conn.execute('SELECT start, stop FROM shots WHERE shots MATCH ? AND source = ? '
                        'ORDER BY start, stop', (query, source)).fetchall()


def selected_plan(path, indexed_source, hits):
    if digest(path) != indexed_source:
        raise ValueError('index belongs to different source bytes')
    if not hits:
        return None
    return keep_plan('10', 48000, 30, [list(span) for span in hits])


class IndexedClipTests(unittest.TestCase):
    def test_search_and_actual_clip(self):
        with TemporaryDirectory() as folder, closing(sqlite3.connect(':memory:')) as db:
            root = Path(folder)
            src, out, other = (root/n for n in ('source.mkv', 'selected.mkv', 'other.mkv'))
            ff('-f', 'lavfi', '-i', 'nullsrc=s=32x32:r=10:d=3,geq=lum=N+32:cb=128:cr=128',
               '-f', 'lavfi', '-i', 'aevalsrc=0.5*sin(2*PI*(200*t+100*t*t)):s=48000:d=3',
               '-c:v', 'ffv1', '-c:a', 'pcm_s16le', src)
            ff('-i', src, '-vf', 'negate', '-c:v', 'ffv1', '-c:a', 'copy', other)
            identity = digest(src)
            assert_clock(self, src, 'v:0', 10, 30)
            assert_clock(self, src, 'a:0', 48000, 144000)
            db.execute('CREATE VIRTUAL TABLE shots USING fts5(source UNINDEXED, start UNINDEXED, '
                       'stop UNINDEXED, text)')
            db.executemany('INSERT INTO shots VALUES (?, ?, ?, ?)', [
                (identity, 20, 26, 'product demo closing'),
                (digest(other), 0, 30, 'product demo'),
                (identity, 8, 20, 'product unrelated demo'),
                (identity, 2, 8, 'opening product demo'),
            ])
            hits = search(db, identity, 'product demo')
            self.assertEqual(hits, [(2, 8), (20, 26)])
            self.assertEqual(search(db, identity, 'missing phrase'), [])
            self.assertEqual(search(db, identity, 'product OR demo'), [])
            self.assertIsNone(selected_plan(src, identity, []))
            self.assertFalse(out.exists())
            with self.assertRaises(ValueError):
                selected_plan(other, identity, hits)
            for invalid in ([(-1, 8)], [(8, 8)], [(20, 31)], [(2, 10), (8, 20)]):
                with self.assertRaises(ValueError):
                    selected_plan(src, identity, invalid)
            plan = selected_plan(src, identity, hits)
            ff('-i', src, '-filter_complex', keep_filters(plan), '-map', '[v]', '-map', '[a]',
               '-c:v', 'ffv1', '-c:a', 'pcm_s16le', '-fps_mode', 'passthrough', out)
            raw, pcm = frames(src), samples(src)
            stride, audio_stride = 32*32*3//2, 9600
            self.assertEqual(frames(out), raw[2*stride:8*stride] + raw[20*stride:26*stride])
            self.assertEqual(samples(out), pcm[2*audio_stride:8*audio_stride] + pcm[20*audio_stride:26*audio_stride])
            assert_clock(self, out, 'v:0', 10, 12)
            assert_clock(self, out, 'a:0', 48000, 57600)
            self.assertEqual(digest(src), identity)
            db.close()
            with self.assertRaises(sqlite3.ProgrammingError):
                search(db, identity, 'product demo')


if __name__ == '__main__':
    unittest.main()
