"""Real local provider probes; synthetic media, no consumer or publication."""
import json
import re
import subprocess
import tempfile
import unittest
from fractions import Fraction
from pathlib import Path
from retime import project_interval
from timebase import keep_plan


def ff(*args, log='error'):
    return subprocess.run(['ffmpeg', '-nostdin', '-y', '-v', log,
                           '-filter_threads', '1', '-filter_complex_threads', '1', *map(str, args)],
                          check=True, capture_output=True, timeout=30)


def probe(path, *args):
    p = subprocess.run(['ffprobe', '-v', 'error', *args, '-of', 'json', str(path)],
                       check=True, capture_output=True, timeout=30)
    return json.loads(p.stdout)


def frames(path):
    return ff('-i', path, '-map', '0:v:0', '-pix_fmt', 'yuv420p', '-fps_mode',
              'passthrough', '-threads', '1', '-f', 'rawvideo', '-').stdout


def samples(path):
    return ff('-i', path, '-map', '0:a:0', '-c:a', 'pcm_s16le', '-f', 's16le', '-').stdout


class ProviderPaths(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)

    def test_02_keyframe_copy_vs_precise_cut(self):
        src, aligned, off, exact = (self.root / n for n in ('src.mkv', 'aligned.mkv', 'off.mkv', 'exact.mkv'))
        ff('-f', 'lavfi', '-i', 'nullsrc=s=32x32:r=10:d=3,geq=lum=N+32:cb=128:cr=128',
           '-c:v', 'libx264', '-qp', '0', '-g', '10', '-keyint_min', '10', '-sc_threshold', '0', '-bf', '0', src)
        fs = probe(src, '-select_streams', 'v:0', '-show_frames')['frames']
        self.assertEqual([i for i, f in enumerate(fs) if f['key_frame']], [0, 10, 20])
        for start, dest in [('1', aligned), ('1.3', off)]:
            ff('-ss', start, '-i', src, '-t', '0.5', '-map', '0:v:0', '-c', 'copy', '-avoid_negative_ts', 'make_zero', dest)
        ff('-i', src, '-vf', 'trim=start_frame=13:end_frame=18,setpts=PTS-STARTPTS', '-c:v', 'ffv1', exact)
        full = frames(src); stride = 32*32*3//2
        self.assertEqual(len(full), 30*stride)
        self.assertEqual(frames(aligned), full[10*stride:15*stride])
        self.assertNotEqual(frames(off), full[13*stride:18*stride])
        self.assertEqual(frames(exact), full[13*stride:18*stride])

    def test_03_vfr_presentation_and_decode(self):
        src = self.root/'vfr.mkv'
        ff('-f', 'lavfi', '-i', 'nullsrc=s=32x32:r=10:d=0.6,geq=lum=N+32:cb=128:cr=128',
           '-vf', "setpts='if(lt(N,3),N,N+2)'", '-fps_mode', 'passthrough', '-c:v', 'ffv1', src)
        d = probe(src, '-select_streams', 'v:0', '-show_streams', '-show_frames')
        stream = d['streams'][0]; tick = Fraction(stream['time_base'])
        pts = [int(f['best_effort_timestamp'])*tick for f in d['frames']]
        self.assertEqual(pts, [Fraction(i,10) for i in (0,1,2,5,6,7)])
        self.assertEqual(stream['codec_name'], 'ffv1')
        self.assertEqual((stream['width'], stream['height']), (32,32))
        self.assertEqual(len(frames(src)), 6*32*32*3//2)
        self.assertNotEqual(pts, [Fraction(i,10) for i in range(6)])

    def test_04_transition_and_overlay(self):
        base = self.root/'base.mkv'; out = self.root/'layer.mkv'
        ff('-f', 'lavfi', '-i', 'color=red:s=32x32:r=10:d=2', '-f', 'lavfi', '-i', 'color=blue:s=32x32:r=10:d=2',
           '-filter_complex', '[0:v][1:v]xfade=transition=fade:duration=0.5:offset=1.5,format=yuv420p',
           '-c:v', 'ffv1', '-fps_mode', 'passthrough', base)
        ff('-i', base, '-f', 'lavfi', '-i', 'color=white:s=8x8:r=10:d=3.5', '-filter_complex',
           "[0:v][1:v]overlay=x=4:y=4:enable='gte(n,10)*lt(n,15)'", '-c:v', 'ffv1', '-fps_mode', 'passthrough', out)
        a, b = frames(base), frames(out); stride=32*32*3//2
        self.assertEqual(len(a), 35*stride); self.assertEqual(len(a), len(b))
        self.assertNotEqual(a[17*stride:18*stride], a[:stride]); self.assertNotEqual(a[17*stride:18*stride], a[-stride:])
        for i in range(35):
            aa, bb = a[i*stride:(i+1)*stride], b[i*stride:(i+1)*stride]
            if 10 <= i < 15:
                self.assertEqual(bb[5*32+5], 235); self.assertEqual(aa[0], bb[0]); self.assertNotEqual(aa,bb)
            else:
                self.assertEqual(aa,bb)

    def test_05_audio_mix_and_loudness(self):
        mix, out = self.root/'mix.wav', self.root/'normalized.wav'
        ff('-f', 'lavfi', '-i', 'sine=frequency=440:sample_rate=48000:duration=4', '-f', 'lavfi', '-i', 'sine=frequency=880:sample_rate=48000:duration=4',
           '-filter_complex', '[0:a]volume=0.5[a];[1:a]volume=0.25[b];[a][b]amix=inputs=2:normalize=0', '-c:a', 'pcm_s16le', mix)
        def measure(path):
            log = ff('-i', path, '-af', 'loudnorm=I=-16:TP=-1.5:LRA=7:print_format=json', '-f', 'null', '-', log='info').stderr.decode()
            return json.loads(re.findall(r'\{[^{}]+\}', log)[-1])
        m = measure(mix)
        self.assertLess(float(m['input_i']), -18)
        filt = ('loudnorm=I=-16:TP=-1.5:LRA=7:linear=true:measured_I='+m['input_i']+':measured_TP='+m['input_tp']+
                ':measured_LRA='+m['input_lra']+':measured_thresh='+m['input_thresh']+':offset='+m['target_offset']+',aresample=48000,atrim=end_sample=192000')
        ff('-i', mix, '-af', filt, '-c:a', 'pcm_s16le', out)
        m2 = measure(out)
        self.assertLessEqual(abs(float(m2['input_i'])+16), 0.5)
        self.assertLessEqual(float(m2['input_tp']), -1.5)
        self.assertEqual(len(samples(mix)), 192000*2); self.assertEqual(len(samples(out)), 192000*2)
        self.assertNotEqual(samples(mix), samples(out))

    def test_06_caption_interval_projection(self):
        p = keep_plan('10', 48000, 30, [[0,10],[20,30]])
        self.assertEqual(project_interval(p,'1/2','5/2'), [(Fraction(1,2),1,Fraction(1,2),1),(2,Fraction(5,2),1,Fraction(3,2))])
        self.assertEqual(project_interval(p,'1','2'), [])
        self.assertEqual(project_interval(p,'2','3'), [(2,3,1,2)])
        with self.assertRaises(ValueError): project_interval(p,'2','1')

    def test_08_delivery_probe_and_decode(self):
        out = self.root/'delivery.mp4'
        ff('-f', 'lavfi', '-i', 'testsrc2=s=64x48:r=30:d=2', '-f', 'lavfi', '-i', 'sine=frequency=440:sample_rate=48000:duration=2',
           '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-movflags', '+faststart', out)
        d=probe(out,'-show_streams','-show_format'); v,a=d['streams']
        self.assertEqual((v['codec_name'], v['pix_fmt'], v['width'], v['height'], v['avg_frame_rate']), ('h264','yuv420p',64,48,'30/1'))
        self.assertEqual((a['codec_name'], a['sample_rate']), ('aac','48000'))
        self.assertEqual(len(frames(out)),60*64*48*3//2)
        self.assertEqual(Fraction(d['format']['duration']),2)
        ff('-xerror', '-i', out, '-map', '0:v:0', '-map', '0:a:0', '-f', 'null', '-')
        bad=self.root/'truncated.mp4'; bad.write_bytes(out.read_bytes()[:len(out.read_bytes())//2])
        self.assertEqual(len(probe(bad,'-show_streams')['streams']), 2)
        with self.assertRaises(subprocess.CalledProcessError):
            ff('-xerror', '-i', bad, '-map', '0:v:0', '-map', '0:a:0', '-f', 'null', '-')


if __name__ == '__main__':
    unittest.main()
