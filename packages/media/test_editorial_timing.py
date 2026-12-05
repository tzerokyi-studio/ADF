"""Scoped output-clock graphic timing checks."""
import unittest
from editorial_timing import graphic_timing, TUTORIAL_PROFILE


class EditorialTimingTest(unittest.TestCase):
    def test_boundaries(self):
        def check(at, word=1):
            return graphic_timing("0.5",4,1,[("result",at,word)],limits=TUTORIAL_PROFILE)["verdict"]
        self.assertEqual(check("1.5"),"PASS")
        self.assertEqual(check("1.5001"),"FAIL")
        self.assertEqual(check(None),"UNKNOWN")
        self.assertEqual(check("4"),"FAIL")
        self.assertEqual(graphic_timing(0,4,0,[],limits=TUTORIAL_PROFILE)["verdict"],"FAIL")
        self.assertEqual(graphic_timing(0,4,0,[("a",None,1),("b",3,1)],limits=TUTORIAL_PROFILE)["verdict"],"FAIL")


if __name__ == "__main__":
    unittest.main()
