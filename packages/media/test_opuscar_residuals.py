import unittest
from fractions import Fraction
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).parent / "chain" / "animation"))
from reading import ReadingPolicy, reading_windows, required_seconds
from sound import SoundEvent, samples, mix_events


class OpuscarResidualCandidates(unittest.TestCase):
    def test_reading_exact_and_missing(self):
        p = ReadingPolicy(Fraction(10), Fraction(5), Fraction(0), Fraction(0))
        self.assertEqual(required_seconds("한글 ABC", p), Fraction(7, 10))
        expected = {"title":"ABC"}
        self.assertEqual(reading_windows(10, 4, expected, [["title"]]*3+[[]], p)["status"], "PASS")
        self.assertEqual(reading_windows(10, 4, expected, [["title"],[],["title"],["title"]], p)["status"], "FAIL")
        self.assertEqual(reading_windows(10, 4, expected, [["title"]]*3, p)["status"], "UNKNOWN")
        self.assertEqual(reading_windows(10, 4, {}, [], p)["status"], "NOT_APPLICABLE")

    def test_material_and_seed(self):
        a = SoundEvent(8, 160, "wood", 7)
        b = SoundEvent(8, 160, "metal", 7)
        self.assertEqual(samples(a, 8000), samples(a, 8000))
        self.assertNotEqual(samples(a, 8000), samples(b, 8000))
        l, r = mix_events([a], 8000, 200)
        self.assertEqual(len(l), 200)
        self.assertEqual(len(r), 200)
        self.assertEqual(l[:8]+l[168:], [0.0]*40)
        with self.assertRaises(ValueError):
            mix_events([a], 8000, 100)



class MusicCandidateTests(unittest.TestCase):
    def test_seeded_string_and_modulation(self):
        from sound import StringTone, string_tone
        a = StringTone(1600, 5)
        b = StringTone(1600, 5, vibrato_hz=5, vibrato_cents=20)
        self.assertEqual(string_tone(a,8000), string_tone(a,8000))
        self.assertNotEqual(string_tone(a,8000), string_tone(b,8000))
        self.assertEqual(len(string_tone(a,8000)),1600)
        self.assertTrue(all(abs(v)<=1 for v in string_tone(a,8000)))

    def test_sample_zones_and_loop(self):
        from sound import SampleZone, choose_zone, pitched_sample, place_mono
        zones=[SampleZone("a",60,1,127,0),SampleZone("b",60,1,127,1)]
        self.assertEqual(choose_zone(zones,61,100,1).id,"b")
        self.assertEqual(pitched_sample([0.,.5,-.5],8000,8000,0,5,(1,3)),[0.,.5,-.5,.5,-.5])
        l,r=[0.]*4,[0.]*4
        place_mono(l,r,[1.],1,.5,-1)
        self.assertEqual(l,[0.,.5,0.,0.])
        self.assertEqual(r,[0.]*4)



class ExtendedAudioTests(unittest.TestCase):
    def test_articulation_and_modal(self):
        from sound import StringTone,string_tone,note_hz,note_envelope,modal_tone
        self.assertEqual(note_hz(69),440)
        spec=StringTone(2400,13,hz=110,stiffness=.2,buzz=.3,tremolo_hz=8,
                        bend_points=((0,0),(2000,100)))
        s=string_tone(spec,8000)
        self.assertEqual(len(s),2400)
        self.assertEqual(s[-1],0)
        self.assertEqual(s,string_tone(spec,8000))
        self.assertEqual(note_envelope([1]*4,2,2),[1,1,1,0])
        self.assertEqual(len(modal_tone(8000,800,440,[(1,.7,.5),(6,.1,.1)],1)),800)

    def test_sample_observation_and_extension(self):
        from sound import sample_observation,extend_sustain
        import math
        self.assertEqual(sample_observation([0,0,.5,.5],2)["onset"],2)
        self.assertEqual(sample_observation([0,0],1)["onset"],None)
        pcm=[.2*math.sin(i*math.pi/10) for i in range(240)]
        a=extend_sustain(pcm,600,(40,220),80,20,10,12)
        self.assertEqual(len(a),600)
        self.assertEqual(a,extend_sustain(pcm,600,(40,220),80,20,10,12))
        self.assertLess(max(abs(x-y) for x,y in zip(a,a[1:])),.1)

    def test_room_and_wav(self):
        from sound import room_impulse,write_pcm16
        import wave
        from tempfile import TemporaryDirectory
        l,r=room_impulse(24000,.02,10,.5,7)
        self.assertEqual(l[:10],[0]*10)
        self.assertNotEqual(l,r)
        self.assertEqual(len(l),490)
        with TemporaryDirectory() as d:
            path=Path(d)/"test.wav"
            write_pcm16(path,24000,l,r)
            with wave.open(str(path),"rb") as w:
                self.assertEqual((w.getnframes(),w.getnchannels(),w.getframerate()),(490,2,24000))
            with self.assertRaises(FileExistsError):
                write_pcm16(path,24000,l,r)


if __name__ == "__main__":
    unittest.main()
