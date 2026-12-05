"""Scoped FFmpeg reuse trial; no Remotion runtime or copied implementation."""
import subprocess
import unittest

PIXELS = 16 * 16 * 3


def render(inputs, graph):
    command = ['ffmpeg', '-v', 'error', '-filter_complex_threads', '1']
    for source in inputs:
        command += ['-f', 'lavfi', '-i', source]
    command += ['-filter_complex', graph + ',format=rgb24', '-f', 'rawvideo',
                '-pix_fmt', 'rgb24', '-fps_mode', 'passthrough', '-threads', '1', '-']
    raw = subprocess.run(command, check=True, capture_output=True).stdout
    if len(raw) % PIXELS:
        raise AssertionError('partial frame')
    return [raw[i:i + PIXELS] for i in range(0, len(raw), PIXELS)]


class FrameTimeReuse(unittest.TestCase):
    def test_overlap_and_visible_boundaries(self):
        frames = render(['color=red:s=16x16:r=30:d=2',
                         'color=blue:s=16x16:r=30:d=2'],
                        '[0:v][1:v]xfade=transition=fade:duration=0.5:offset=1.5')
        self.assertEqual(len(frames), 105)
        self.assertEqual(frames[44], frames[45])
        self.assertNotEqual(frames[52], frames[44])
        self.assertNotEqual(frames[52], frames[60])
        self.assertEqual(frames[60], frames[104])
        red, _, blue = frames[52][:3]
        self.assertTrue(0 < red < 254 and 0 < blue < 255)

    def test_nested_trim_retains_source_frame_identity(self):
        source = ['nullsrc=s=16x16:r=30:d=3,geq=lum=N+16:cb=128:cr=128']
        full = render(source, '[0:v]null')
        direct = render(source, '[0:v]trim=start_frame=15:end_frame=45,setpts=PTS-STARTPTS')
        nested = render(source, '[0:v]trim=start_frame=10,setpts=PTS-STARTPTS,'
                        'trim=start_frame=5:end_frame=35,setpts=PTS-STARTPTS')
        self.assertEqual(len(full), 90)
        self.assertEqual(len(nested), 30)
        self.assertEqual(direct, full[15:45])
        self.assertEqual(nested, direct)
        self.assertNotEqual(full[14:44], nested)

    def test_output_rate_changes_frame_count_not_duration(self):
        for fps in (24, 30):
            with self.subTest(fps=fps):
                frames = render([f'color=red:s=16x16:r={fps}:d=2',
                                 f'color=blue:s=16x16:r={fps}:d=2'],
                                '[0:v][1:v]xfade=transition=fade:duration=0.5:offset=1.5')
                self.assertEqual(len(frames), 7 * fps // 2)


if __name__ == '__main__':
    unittest.main()
