"""Bounded provider proofs: scene markers, durable LUT, and audible mix."""
import hashlib
import json
import re
import struct
from statistics import median, mean
import subprocess
import unittest
import wave
from pathlib import Path
from tempfile import TemporaryDirectory


def ff(*args, data=None):
    return subprocess.run(['ffmpeg', '-nostdin', '-y', '-v', 'error', '-filter_threads', '1',
                           '-filter_complex_threads', '1', *map(str, args)], input=data,
                          capture_output=True, check=True, timeout=30).stdout


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def video(path, data):
    ff('-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', '16x16', '-r', '10', '-i', '-',
       '-c:v', 'ffv1', '-pix_fmt', 'bgr0', path, data=data)


def pixels(path):
    return ff('-i', path, '-pix_fmt', 'rgb24', '-threads', '1', '-f', 'rawvideo', '-')


def wav(path, samples):
    with wave.open(str(path), 'wb') as w:
        w.setparams((1, 2, 48000, 0, 'NONE', 'not compressed'))
        w.writeframes(struct.pack('<'+'h'*len(samples), *samples))


def pcm(path):
    raw = ff('-i', path, '-map', '0:a:0', '-ac', '1', '-ar', '48000', '-f', 's16le', '-')
    return list(struct.unpack('<'+'h'*(len(raw)//2), raw))


class MediaResiduals(unittest.TestCase):
    def test_actual_scene_markers(self):
        with TemporaryDirectory() as d:
            p = Path(d)/'scene.mkv'
            frames = []
            for i in range(20):
                base = 16 if i < 5 or i >= 13 else 235
                frame = bytearray([base]*768)
                frame[(i%16)*3:(i%16)*3+3] = b'\x80'*3
                frames.append(bytes(frame))
            video(p, b''.join(frames))
            self.assertEqual(pixels(p), b''.join(frames))
            original = sha(p)
            def marks(threshold):
                raw = ff('-i', p, '-vf', f"scdet=threshold={threshold},metadata=mode=print:key=lavfi.scd.time:file=-", '-f', 'null', '-').decode()
                return [int(x) for x in re.findall(r'frame:(\d+)', raw)]
            self.assertEqual(marks(10), [5, 13])
            self.assertEqual(marks(20), [5, 13])
            self.assertEqual(sha(p), original)

    def test_persisted_cube_reuse_and_zero(self):
        with TemporaryDirectory() as d:
            root = Path(d)
            ref, cube, manifest = (root/n for n in ('ref.mkv', 'look.cube', 'pack.json'))
            video(ref, bytes((0, 64, 128))*256)
            target = pixels(ref)[:3]
            self.assertEqual(target, bytes((0, 64, 128)))
            cube.write_text('LUT_3D_SIZE 2\n'+'\n'.join(f'{b} {g} {r}' for b in range(2) for g in range(2) for r in range(2))+'\n')
            manifest.write_text(json.dumps({'scope':'rgb-swap-fixture', 'reference':sha(ref),
                                             'lut':sha(cube), 'target':list(target)}))
            def load():
                pack = json.loads(manifest.read_text())
                if pack['reference'] != sha(ref) or pack['lut'] != sha(cube) or 'target' not in pack:
                    raise ValueError('stale or incomplete pack')
                return pack
            for i, rgb in enumerate([(128,64,0), (200,40,10)]):
                src, out = root/f'take{i}.mkv', root/f'out{i}.mkv'
                video(src, bytes(rgb)*256)
                before = sha(src)
                self.assertEqual(load()['target'][0], 0)
                ff('-i', src, '-vf', f'lut3d=file={cube}:interp=trilinear', '-c:v', 'ffv1', '-pix_fmt', 'bgr0', out)
                actual = pixels(out)
                self.assertEqual(len(actual), 768)
                self.assertLessEqual(max(abs(a-b) for a,b in zip(actual, bytes(rgb[::-1])*256)), 1)
                self.assertEqual(sha(src), before)
            pack = load()
            del pack['target']
            manifest.write_text(json.dumps(pack))
            with self.assertRaises(ValueError):
                load()
            pack['target'] = [0,64,128]
            manifest.write_text(json.dumps(pack))
            cube.write_text('changed')
            with self.assertRaises(ValueError):
                load()

    def test_sparse_screen_plate_and_robust_measurement(self):
        with TemporaryDirectory() as d:
            root = Path(d)
            base, plate, out = (root/n for n in ('base.mkv','plate.mkv','out.mkv'))
            bg = bytes((64,96,128))*256
            fx = bytes((255,0,0))*4 + bytes(252*3)
            video(base, bg); video(plate, fx)
            observed = pixels(plate)
            self.assertEqual(sum(any(observed[i:i+3]) for i in range(0,len(observed),3)), 4)
            ff('-i', base, '-i', plate, '-filter_complex', '[0:v]format=gbrp[a];[1:v]format=gbrp[b];[a][b]blend=all_mode=screen[v]', '-map', '[v]', '-c:v', 'ffv1', '-pix_fmt', 'bgr0', out)
            actual = pixels(out)
            self.assertEqual(actual, bytes((255,96,128))*4+bg[12:])
            values = list(observed[::3])
            med = median(values)
            self.assertEqual((med, median(abs(v-med) for v in values)), (0,0))
            self.assertGreater(mean(values), med)
            self.assertGreater(sum(any(bg[i:i+3]) for i in range(0,len(bg),3)), 64)

    def test_linked_audio_timing_and_silent_counterexample(self):
        with TemporaryDirectory() as d:
            root = Path(d)
            a,b,out,muted = (root/n for n in ('a.wav','b.wav','mix.wav','muted.wav'))
            x = [1000,-1000]*2400
            y = [2000,2000,-2000,-2000]*1200
            wav(a,x); wav(b,y)
            before = (sha(a),sha(b))
            filt = '[1:a]adelay=2400S:all=1[b];[0:a][b]amix=inputs=2:duration=longest:normalize=0[m]'
            ff('-i', a, '-i', b, '-filter_complex', filt, '-map', '[m]', '-c:a', 'pcm_s16le', out)
            expected = [(x[i] if i<len(x) else 0)+(y[i-2400] if 2400<=i<7200 else 0) for i in range(7200)]
            self.assertEqual(pcm(out), expected)
            ff('-i', out, '-af', 'volume=0', '-c:a', 'pcm_s16le', muted)
            self.assertEqual(len(pcm(muted)), len(expected))
            self.assertFalse(any(pcm(muted)))
            self.assertTrue(any(expected))
            self.assertEqual((sha(a),sha(b)), before)


if __name__ == '__main__':
    unittest.main()
