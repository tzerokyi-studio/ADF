import unittest
from fractions import Fraction
from voice_map import VoiceMap
class VoiceMapTest(unittest.TestCase):
    def test_exact_inverse(self):
        m=VoiceMap.from_accepted(['한','단어'],['한','단어'],[0,1],[0,2],3,4)
        for x,y in [(0,0),(Fraction(1,2),1),(1,2),(2,3),(3,4)]:
            self.assertEqual(m.map(x),y); self.assertEqual(m.map(y,True),x)
        with self.assertRaises(ValueError): m.map(5)
    def test_reject_same_count_changed_text(self):
        with self.assertRaises(ValueError): VoiceMap.from_accepted(['a'],['b'],[0],[0],1,1)
    def test_reject_nonmonotone(self):
        with self.assertRaises(ValueError): VoiceMap.from_accepted(['a','b'],['a','b'],[0,1],[0,0],2,2)
