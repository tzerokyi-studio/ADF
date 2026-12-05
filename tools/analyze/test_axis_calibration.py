import unittest
from fractions import Fraction as F
from axis_calibration import calibrate


class CalibrationTests(unittest.TestCase):
    def setUp(self):
        self.a = ((0,100),(10,250))
        self.b = ((20,300),(40,650))
        self.c = ((10,200),(25,450))

    def test_exact_unequal_scales_and_inverse(self):
        m = calibrate('page1@zoom1',self.a,self.b,self.c,(0,0))
        self.assertEqual(m.scale,(F(3,2),F(2)))
        self.assertEqual(m.origin,(10,50))
        self.assertEqual(m.document_point((11,451),frame='page1@zoom1'),(F(2,3),F(401,2)))
        with self.assertRaises(ValueError):
            m.document_point((11,451),frame='page2@zoom1')

    def test_check_tolerance_boundary(self):
        c = ((10,200),(26,450))
        calibrate('p',self.a,self.b,c,(1,0))
        with self.assertRaises(ValueError):
            calibrate('p',self.a,self.b,c,(F(9,10),0))

    def test_degenerate_and_nonpositive(self):
        for b in [((0,300),(40,650)),((20,300),(0,650)),((20,300),(10,650))]:
            with self.subTest(b=b), self.assertRaises(ValueError):
                calibrate('p',self.a,b,self.c,(0,0))

    def test_missing_or_invalid_evidence(self):
        for frame,c,t in [('',self.c,(0,0)),('p',self.a,(0,0)),('p',self.c,(-1,0)),('p',self.c,(float('nan'),0)),('p',self.c,(True,0))]:
            with self.subTest(frame=frame,c=c,t=t), self.assertRaises(ValueError):
                calibrate(frame,self.a,self.b,c,t)


if __name__ == '__main__':
    unittest.main()
