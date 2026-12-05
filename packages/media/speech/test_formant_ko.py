"""Scoped deterministic tests, not listening or pronunciation parity."""
import pathlib
import struct
import tempfile
import unittest
import wave
import formant_ko as m


class FormantTest(unittest.TestCase):
    def test_phonemes(self):
        self.assertEqual(len(m.FINAL), 28)
        self.assertEqual(m.phonemes("국물"), [["ㄱ","ㅜ","ㅇ"],["ㅁ","ㅜ","ㄹ"]])
        self.assertEqual(m.phonemes("먹어"), [["ㅁ","ㅓ"," "],["ㄱ","ㅓ"," "]])
        self.assertEqual(m.phonemes("아"), [["ㅇ","ㅏ"," "]])

    def test_wave_and_boundaries(self):
        with tempfile.TemporaryDirectory() as d:
            p = pathlib.Path(d)
            a = m.synthesize("아 에 이 오 우 으 어", p/"a.wav")
            m.synthesize("아 에 이 오 우 으 어", p/"b.wav")
            self.assertEqual((p/"a.wav").read_bytes(), (p/"b.wav").read_bytes())
            with wave.open(str(p/"a.wav")) as w:
                self.assertEqual((w.getnframes(),w.getframerate(),w.getnchannels(),w.getsampwidth()),
                                 (a["samples"],16000,1,2))
                vals = struct.unpack(f"<{w.getnframes()}h",w.readframes(w.getnframes()))
                self.assertEqual(max(map(abs,vals)),26000)
            for text in ("漢字", "", "123"):
                with self.assertRaises(ValueError):
                    m.synthesize(text,p/"bad.wav")
            self.assertFalse((p/"bad.wav").exists())
            with self.assertRaises(FileExistsError):
                m.synthesize("아",p/"a.wav")

    def test_bilingual(self):
        import formant_en as e
        self.assertEqual(e.pronounce("hello")[0], ("HH","AH0","L","OW1"))
        self.assertEqual(e.pronounce("world")[0], ("W","ER1","L","D"))
        self.assertEqual(e.pronounce("GPU")[1], "initialism")
        self.assertEqual(e.pronounce("cat")[0], ("K","AE1","T"))
        self.assertEqual(e.pronounce("DON'T")[0], ("D","OW1","N","T"))
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d)
            (p/"dict.txt").write_text("planet P L AE1 N AH0 T\nplanet(2) P L AE1 N IH0 T\n")
            lex=e.load_lexicon(p/"dict.txt")
            self.assertEqual(e.pronounce("planet",lex),( ("P","L","AE1","N","AH0","T"),"lexicon"))
            t="Hello안녕world. cat"
            a=m.synthesize(t,p/"a.wav"); m.synthesize(t,p/"b.wav")
            self.assertEqual(a["english_guesses"],["cat"])
            self.assertEqual((p/"a.wav").read_bytes(),(p/"b.wav").read_bytes())
            self.assertEqual([x["word"] for x in a["phonemes"] if isinstance(x,dict)],["Hello","world","cat"])
            self.assertIn(["ㅇ","ㅏ","ㄴ"],a["phonemes"])
            with wave.open(str(p/"a.wav")) as w:
                self.assertEqual(w.getnframes(),a["samples"])
                self.assertEqual(w.getframerate(),16000)


if __name__ == "__main__":
    unittest.main()
