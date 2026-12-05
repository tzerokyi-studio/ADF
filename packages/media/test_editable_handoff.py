"""Bounded local interchange and grade proofs; no native NLE claim."""
import hashlib
import subprocess
import unittest
import xml.etree.ElementTree as ET
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory

FPS, W, H = 25, 16, 16
STRIDE = W * H * 3


def ff(*args, data=None):
    return subprocess.run(['ffmpeg', '-nostdin', '-y', '-v', 'error', '-filter_threads', '1',
                           *map(str, args)], input=data, capture_output=True, check=True, timeout=30).stdout


def write_video(path, data):
    ff('-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{W}x{H}', '-r', FPS, '-i', '-',
       '-c:v', 'ffv1', '-pix_fmt', 'bgr0', path, data=data)


def read_video(path):
    return ff('-i', path, '-map', '0:v:0', '-pix_fmt', 'rgb24', '-threads', '1',
              '-fps_mode', 'passthrough', '-f', 'rawvideo', '-')


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def rational(frames):
    return str(Fraction(frames, FPS)) + 's'


def frame_time(value):
    if not value.endswith('s'):
        raise ValueError('missing time unit')
    n = Fraction(value[:-1]) * FPS
    if n.denominator != 1 or n < 0:
        raise ValueError('off-grid or negative time')
    return int(n)


def read_cuts(path, source, expected_digest):
    if digest(source) != expected_digest:
        raise ValueError('stale source')
    root = ET.parse(path).getroot()
    asset = root.find('./resources/asset')
    seq = root.find('.//sequence')
    if asset.find('media-rep').get('src') != source.as_uri():
        raise ValueError('wrong source link')
    cursor, cuts = 0, []
    for clip in seq.findall('./spine/asset-clip'):
        start, duration = map(frame_time, (clip.get('start'), clip.get('duration')))
        if (clip.get('ref') != asset.get('id') or frame_time(clip.get('offset')) != cursor
                or duration <= 0 or start + duration > frame_time(asset.get('duration'))):
            raise ValueError('invalid clip')
        cuts.append((start, start + duration))
        cursor += duration
    if not cuts or frame_time(seq.get('duration')) != cursor:
        raise ValueError('invalid sequence duration')
    return cuts


class EditableHandoffTests(unittest.TestCase):
    def test_exact_saved_interchange_to_actual_media(self):
        with TemporaryDirectory() as folder:
            root = Path(folder)
            src, out, xml, edl = (root/n for n in ('source.mkv', 'out.mkv', 'edit.fcpxml', 'edit.edl'))
            source = b''.join(bytes((i*10, 80, 160))*W*H for i in range(12))
            write_video(src, source)
            identity = digest(src)
            self.assertEqual(read_video(src), source)
            x = ET.Element('fcpxml', version='1.9')
            resources = ET.SubElement(x, 'resources')
            ET.SubElement(resources, 'format', id='r0', frameDuration='1/25s', width='16', height='16')
            asset = ET.SubElement(resources, 'asset', id='r1', start='0s', duration=rational(12), hasVideo='1', format='r0')
            ET.SubElement(asset, 'media-rep', kind='original-media', src=src.as_uri())
            seq = ET.SubElement(ET.SubElement(ET.SubElement(ET.SubElement(x, 'library'), 'event'), 'project'),
                                'sequence', format='r0', duration=rational(7), tcFormat='NDF')
            spine = ET.SubElement(seq, 'spine')
            for a,b,offset in [(2,5,0),(7,11,3)]:
                ET.SubElement(spine, 'asset-clip', ref='r1', start=rational(a), duration=rational(b-a), offset=rational(offset))
            ET.ElementTree(x).write(xml, encoding='utf-8', xml_declaration=True)
            edl.write_text('TITLE: FIXTURE\nFCM: NON-DROP FRAME\n\n'
                           '001 AX V C 00:00:00:02 00:00:00:05 00:00:00:00 00:00:00:03\n'
                           '* FROM CLIP NAME: source.mkv\n'
                           '002 AX V C 00:00:00:07 00:00:00:11 00:00:00:03 00:00:00:07\n'
                           '* FROM CLIP NAME: source.mkv\n', encoding='utf-8')
            cuts = read_cuts(xml, src, identity)
            self.assertEqual(cuts, [(2,5),(7,11)])
            rows = [s.split() for s in edl.read_text().splitlines() if s[:3].isdigit()]
            values = [[int(tc.split(':')[-1]) for tc in row[4:]] for row in rows]
            self.assertEqual(values, [[2,5,0,3],[7,11,3,7]])
            self.assertEqual([(r[0],r[1]) for r in values], cuts)
            selector = '+'.join(f'between(n,{a},{b-1})' for a,b in cuts)
            ff('-i', src, '-vf', f"select='{selector}',setpts=N/{FPS}/TB", '-c:v', 'ffv1', '-pix_fmt', 'bgr0', out)
            self.assertEqual(read_video(out), source[2*STRIDE:5*STRIDE]+source[7*STRIDE:11*STRIDE])
            self.assertEqual(digest(src), identity)
            spine[1].set('offset', '1/100s')
            ET.ElementTree(x).write(xml)
            with self.assertRaises(ValueError):
                read_cuts(xml, src, identity)
            with self.assertRaises(ValueError):
                read_cuts(xml, src, 'wrong-digest')

    def test_preclamp_evidence_and_actual_grade(self):
        with TemporaryDirectory() as folder:
            src, out = (Path(folder)/n for n in ('source.mkv', 'grade.mkv'))
            source = bytes((245,80,30, 80,100,120))*(W*H//2)
            write_video(src, source)
            red = [v+20 for v in source[::3]]
            self.assertEqual(sum(v>255 for v in red), W*H//2)
            ff('-i', src, '-vf', 'lutrgb=r=val+20', '-c:v', 'ffv1', '-pix_fmt', 'bgr0', out)
            actual = read_video(out)
            expected = bytes(min(v+20,255) if i%3==0 else v for i,v in enumerate(source))
            self.assertEqual(actual, expected)
            self.assertTrue(all(0 <= v <= 255 for v in actual))
            self.assertEqual(sum(v==255 for v in actual[::3]), W*H//2)
            self.assertEqual(read_video(src), source)
            self.assertEqual(min(255,255), min(265,255))


if __name__ == '__main__':
    unittest.main()
