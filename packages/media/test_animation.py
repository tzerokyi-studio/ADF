"""Independent frame-index checks and a real animated-image/FFmpeg composition."""
import unittest
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory
from PIL import Image
from animation import AnimationClock
from test_provider_paths import ff


class AnimationTests(unittest.TestCase):
    def test_boundaries_and_order(self):
        clock = AnimationClock.from_durations(['1/10', '1/5', '1/10'])
        self.assertEqual([clock.sample(n, 10)[0] for n in [0, 1, 2, 3, 4, 5]], [0, 1, 1, 2, 0, 1])
        self.assertEqual(clock.sample(4, 10), (0, Fraction(0), 1))
        self.assertEqual(clock.sample(4, 10, end='hold'), (2, Fraction(2,5), 0))
        self.assertIsNone(clock.sample(4, 10, end='clear'))
        self.assertEqual(clock.sample(1, 10, speed='2'), (1, Fraction(1,5), 0))
        self.assertEqual(clock.sample(2, 10, speed='1/2'), (1, Fraction(1,10), 0))
        self.assertEqual([clock.sample(n, 10)[0] for n in [5, 0, 3, 1, 5]], [1, 0, 2, 1, 1])
        for ds in ([], [0], [0.1], [True]):
            with self.assertRaises(ValueError): AnimationClock.from_durations(ds)
        for kwargs in ({'frame': -1, 'fps': 10}, {'frame': 0, 'fps': 0}, {'frame': 0, 'fps': 10, 'end': 'unknown'}):
            with self.assertRaises(ValueError): clock.sample(**kwargs)

    def test_actual_gif_to_fixed_rate_video(self):
        with TemporaryDirectory() as folder:
            root = Path(folder)
            gif, out = root/'source.gif', root/'out.mkv'
            colors = [(255, 0, 0), (0, 255, 0), (0, 0, 255)]
            images = [Image.new('RGB', (16,16), c) for c in colors]
            images[0].save(gif, save_all=True, append_images=images[1:], duration=[100,200,100], loop=0)
            with Image.open(gif) as im:
                decoded, durations = [], []
                for i in range(im.n_frames):
                    im.seek(i)
                    durations.append(Fraction(im.info['duration'],1000))
                    decoded.append(im.convert('RGB').tobytes())
            self.assertEqual(durations, [Fraction(1,10), Fraction(1,5), Fraction(1,10)])
            self.assertEqual(decoded, [x.tobytes() for x in images])
            clock = AnimationClock.from_durations(durations)
            for i in range(8):
                Image.frombytes('RGB', (16,16), decoded[clock.sample(i,10)[0]]).save(root/f'{i:02d}.png')
            ff('-framerate','10','-i',root/'%02d.png','-c:v','ffv1','-pix_fmt','bgr0',out)
            actual = ff('-i',out,'-pix_fmt','rgb24','-fps_mode','passthrough','-threads','1','-f','rawvideo','-').stdout
            self.assertEqual(actual, b''.join(images[i].tobytes() for i in [0,1,1,2,0,1,1,2]))


if __name__ == '__main__':
    unittest.main()
