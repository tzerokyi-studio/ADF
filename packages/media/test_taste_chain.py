"""Synthetic reference cadence and RGB chroma transfer; no live provider."""
import json
import subprocess
import unittest
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory

W, H, FPS = 16, 16, 10
STRIDE = W * H * 3


def ff(*args, data=None):
    return subprocess.run(['ffmpeg', '-nostdin', '-y', '-v', 'error', '-filter_threads', '1',
                           *map(str, args)], input=data, capture_output=True, check=True, timeout=30).stdout


def encode(path, data):
    ff('-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{W}x{H}', '-r', FPS, '-i', '-',
       '-c:v', 'ffv1', '-pix_fmt', 'bgr0', path, data=data)


def decode(path):
    data = ff('-i', path, '-map', '0:v:0', '-pix_fmt', 'rgb24', '-fps_mode', 'passthrough',
              '-threads', '1', '-f', 'rawvideo', '-')
    if not data or len(data) % STRIDE:
        raise ValueError('missing or partial raster')
    return [data[i:i+STRIDE] for i in range(0, len(data), STRIDE)]


def clock(path, count):
    raw = subprocess.check_output(['ffprobe', '-v', 'error', '-select_streams', 'v:0',
                                   '-show_streams', '-show_frames', '-of', 'json', str(path)], timeout=30)
    j = json.loads(raw)
    tick = Fraction(j['streams'][0]['time_base'])
    return [int(f['best_effort_timestamp'])*tick for f in j['frames']] == [Fraction(i, FPS) for i in range(count)]


def raster(shots):
    return b''.join(bytes(rgb)*W*H*n for n, rgb in shots)


def cadence(frames):
    starts = [0] + [i for i in range(1, len(frames))
                    if sum(abs(a-b) for a,b in zip(frames[i-1], frames[i])) >= 30*STRIDE]
    return [b-a for a,b in zip(starts, starts[1:]+[len(frames)])]


def chroma(frames):
    return {(f[i]-f[i+1], f[i+2]-f[i+1]) for f in frames for i in range(0, STRIDE, 3)}


def take_groups(shots, allowed, maximum):
    if not shots or not allowed or any(type(x) is not int or x <= 0 for x in (*shots, *allowed, maximum)):
        raise ValueError('positive integer seconds required')
    groups, current = [], []
    for shot in shots:
        if shot > maximum:
            raise ValueError('shot cannot fit')
        if current and sum(current)+shot > maximum:
            groups.append(current)
            current = []
        current.append(shot)
    groups.append(current)
    out = []
    for group in groups:
        choices = [d for d in allowed if sum(group) <= d <= maximum]
        if not choices:
            raise ValueError('no supported provider duration')
        out.append((tuple(group), min(choices)))
    return out


class TasteChainTests(unittest.TestCase):
    def test_reference_to_two_local_edits(self):
        with TemporaryDirectory() as folder:
            root = Path(folder)
            ref = root/'reference.mkv'
            encode(ref, raster([(4,(20,30,40)), (7,(80,90,100)), (5,(140,150,160))]))
            observed = decode(ref)
            self.assertTrue(clock(ref, 16))
            durations = cadence(observed)
            target_chroma = chroma(observed)
            self.assertEqual(durations, [4,7,5])
            self.assertEqual(target_chroma, {(-10,10)})
            for number, values in enumerate([(30,80,130), (40,90,150)]):
                src, out = root/f'take{number}.mkv', root/f'out{number}.mkv'
                encode(src, raster([(10,(v,v,v)) for v in values]))
                source = decode(src)
                self.assertTrue(clock(src, 30))
                self.assertEqual(cadence(source), [10,10,10])
                self.assertNotEqual(chroma(source), target_chroma)
                starts = [1,11,21]
                spans = [(start,start+length) for start,length in zip(starts,durations)]
                self.assertTrue(all(end <= base+10 for (_,end),base in zip(spans,(0,10,20))))
                trim = '+'.join(f'between(n,{a},{b-1})' for a,b in spans)
                red, blue = next(iter(target_chroma))
                ff('-i', src, '-vf', f"select='{trim}',setpts=N/{FPS}/TB,lutrgb=r=val+({red}):b=val+({blue})",
                   '-c:v', 'ffv1', '-pix_fmt', 'bgr0', '-r', FPS, '-fps_mode', 'cfr', out)
                actual = decode(out)
                expected = [bytes(x+(-10 if i%3==0 else 10 if i%3==2 else 0)
                                  for i,x in enumerate(f)) for a,b in spans for f in source[a:b]]
                self.assertEqual(actual, expected)
                self.assertEqual(cadence(actual), durations)
                self.assertEqual(chroma(actual), target_chroma)
                self.assertTrue(clock(out, 16))
                self.assertEqual(decode(src), source)
            self.assertEqual(cadence([observed[0]]*16), [16])
            self.assertNotEqual(cadence([observed[0]]*16), durations)

    def test_offline_take_budget(self):
        shots = [1,1,2,1,1,2]
        allowed = [4,5,6]
        plan = take_groups(shots, allowed, 4)
        self.assertEqual(plan, [((1,1,2),4), ((1,1,2),4)])
        self.assertEqual([s for group,_ in plan for s in group], shots)
        self.assertEqual(sum(d for _,d in plan), 8)
        self.assertEqual(sum(min(d for d in allowed if d >= s) for s in shots), 24)
        for bad in ([5], [0], [], [True]):
            with self.assertRaises(ValueError):
                take_groups(bad, allowed, 4)
        with self.assertRaises(ValueError):
            take_groups([1], [5], 4)


if __name__ == '__main__':
    unittest.main()
