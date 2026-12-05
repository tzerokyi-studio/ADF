"""Offline delivery boundary fixture: actual files, simulated provider receipts."""
import hashlib
import json
import subprocess
import unittest
from dataclasses import dataclass, replace
from pathlib import Path
from tempfile import TemporaryDirectory


def ff(*args):
    subprocess.run(['ffmpeg', '-nostdin', '-v', 'error', '-y', '-filter_threads', '1',
                    *map(str, args)], check=True, capture_output=True, timeout=30)


def inspect(path):
    raw = subprocess.check_output(['ffprobe', '-v', 'error', '-show_streams', '-show_format',
                                   '-of', 'json', str(path)], timeout=30)
    j = json.loads(raw)
    v = next(s for s in j['streams'] if s['codec_type'] == 'video')
    a = next(s for s in j['streams'] if s['codec_type'] == 'audio')
    return (v['width'], v['height'], v['codec_name'], a['codec_name'],
            j['format']['duration'], int(j['format']['size']))


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


@dataclass(frozen=True)
class Post:
    account: str
    media: str
    text: str
    privacy: str
    disclosure: bool
    schedule: str


class DistributionTests(unittest.TestCase):
    def test_actual_portrait_delivery(self):
        with TemporaryDirectory() as directory:
            src, out = (Path(directory)/n for n in ('source.mp4', 'portrait.mp4'))
            ff('-f', 'lavfi', '-i', 'testsrc2=s=64x36:r=10:d=1', '-f', 'lavfi',
               '-i', 'sine=frequency=440:sample_rate=48000:duration=1', '-c:v', 'libx264',
               '-c:a', 'aac', src)
            before = digest(src)
            self.assertEqual(inspect(src)[:4], (64,36,'h264','aac'))
            ff('-i', src, '-vf', 'scale=32:18,pad=36:64:(ow-iw)/2:(oh-ih)/2,setsar=1',
               '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-c:a', 'copy', out)
            w,h,v,a,d,size = inspect(out)
            self.assertEqual((w,h,v,a), (36,64,'h264','aac'))
            self.assertEqual(float(d), 1.0)
            self.assertEqual(size, out.stat().st_size)
            ff('-xerror', '-i', out, '-map', '0:v:0', '-map', '0:a:0', '-f', 'null', '-')
            self.assertEqual(digest(src), before)
            self.assertNotEqual(digest(out), before)

    def test_simulated_per_target_reconciliation(self):
        approved = (Post('a','digest-1','caption A','private',False,'now'),
                    Post('b','digest-1','title B','unlisted',True,'2026-01-01T12:00:00+09:00'),
                    Post('c','digest-1','caption C','private',False,'now'))
        for field,value in [('account','other'),('media','digest-2'),('text','changed'),
                            ('privacy','public'),('disclosure',True),('schedule','later')]:
            self.assertNotIn(replace(approved[0], **{field:value}), approved)
        calls, receipts = [], {}
        def submit(post):
            if post not in approved or post.account in receipts:
                return
            calls.append(post.account)
            receipts[post.account] = {'a': ('published','returned-link'),
                                      'b': ('queued','job-b'),
                                      'c': ('unknown','job-c')}[post.account]

        submit(replace(approved[0], privacy='public'))
        self.assertEqual(calls, [])
        for post in approved:
            submit(post)
        for post in approved:
            submit(post)
        self.assertEqual(calls, ['a','b','c'])
        self.assertEqual(receipts['a'], ('published','returned-link'))
        self.assertEqual(receipts['b'], ('queued','job-b'))
        self.assertEqual(receipts['c'], ('unknown','job-c'))
        status_calls = []
        def status(job):
            status_calls.append(job)
            return ('published','returned-link-c')
        receipts['c'] = status(receipts['c'][1])
        self.assertEqual(status_calls, ['job-c'])
        self.assertEqual(calls, ['a','b','c'])
        self.assertEqual(receipts['c'], ('published','returned-link-c'))
        self.assertNotEqual(receipts['b'][0], 'published')


if __name__ == '__main__':
    unittest.main()
