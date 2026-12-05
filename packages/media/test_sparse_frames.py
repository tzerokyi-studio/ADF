"""Bounded sparse presentation-time observation using the existing provider."""
import unittest
from bisect import bisect_right
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory
from test_provider_paths import ff, frames, probe


class SparseFrames(unittest.TestCase):
    def test_vfr_sparse_requests_keep_identity_and_order(self):
        with TemporaryDirectory() as folder:
            src = Path(folder) / 'source.mkv'
            ff('-f', 'lavfi', '-i', 'nullsrc=s=32x32:r=10:d=0.6,geq=lum=N+32:cb=128:cr=128',
               '-vf', "setpts='if(lt(N,3),N,N+2)+2'", '-fps_mode', 'passthrough', '-c:v', 'ffv1', src)
            meta = probe(src, '-select_streams', 'v:0', '-show_streams', '-show_frames')
            tick = Fraction(meta['streams'][0]['time_base'])
            pts = [int(f['best_effort_timestamp'])*tick for f in meta['frames']]
            self.assertEqual(pts, [Fraction(i,10) for i in (2,3,4,7,8,9)])
            requests = [Fraction(i,100) for i in (75,10,45,70,45,90)]
            selected = [bisect_right(pts, t)-1 for t in requests]
            self.assertEqual(selected, [3,-1,2,3,2,5])
            full = frames(src)
            stride = 32*32*3//2
            self.assertEqual(len(full), 6*stride)
            distinct = sorted({i for i in selected if i >= 0})
            expr = '+'.join(f'eq(n,{i})' for i in distinct)
            raw = ff('-i', src, '-map', '0:v:0', '-vf', f"select='{expr}'", '-pix_fmt', 'yuv420p',
                     '-fps_mode', 'passthrough', '-threads', '1', '-f', 'rawvideo', '-').stdout
            self.assertEqual(len(raw), len(distinct)*stride)
            observed = {i: raw[k*stride:(k+1)*stride] for k,i in enumerate(distinct)}
            output = [observed.get(i) for i in selected]
            expected = [full[i*stride:(i+1)*stride] if i >= 0 else None for i in (3,-1,2,3,2,5)]
            self.assertEqual(output, expected)
            self.assertNotEqual(output[2], full[3*stride:4*stride])
            self.assertEqual(output[2], output[4])
            self.assertIsNone(output[1])


if __name__ == '__main__':
    unittest.main()
