import itertools
import unittest
from cash_path import project


class Probe(unittest.TestCase):
    def test_timing(self):
        a = project(30, [('m1',0,40),('m2',100,20)])
        b = project(30, [('m1',100,40),('m2',0,20)])
        self.assertEqual(a['ending_balance'], b['ending_balance'])
        self.assertEqual((a['first_breach'], a['minimum_balance']), ({'kind':'period','id':'m1'}, -10))
        self.assertEqual(b['state'], 'NO_BREACH')

    def test_unknown_never_zero(self):
        self.assertEqual(project(10,[('a',None,4),('b',20,0)])['path'], [('a',None),('b',None)])
        self.assertEqual(project(10,[('a',0,None)])['state'], 'UNKNOWN')

    def test_known_breach_survives_unknown(self):
        r = project(5,[('a',0,6),('b',None,0)])
        self.assertEqual((r['state'],r['first_breach'],r['minimum_balance']), ('BREACH',{'kind':'period','id':'a'},None))

    def test_floor(self):
        self.assertEqual(project(5,[('a',0,2)],floor=3)['state'],'NO_BREACH')
        self.assertEqual(project(5,[('a',0,3)],floor=3)['first_breach'],{'kind':'period','id':'a'})
        self.assertEqual(project(1,[],floor=2)['first_breach'],{'kind':'opening'})

    def test_large_exact(self):
        n=2**100
        self.assertEqual(project(n,[('a',1,n)])['ending_balance'],1)

    def test_invalid(self):
        for rows in ([('a',-1,0)],[('a',True,0)],[('a',1.5,0)],[('a',0,0),('a',0,0)]):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                project(0,rows)

    def test_exhaustive_prefix_oracle(self):
        for opening in range(3):
            for flows in itertools.product(range(-2,3),repeat=3):
                rows=[(str(i),max(x,0),max(-x,0)) for i,x in enumerate(flows)]
                expected=[opening+sum(flows[:i]) for i in range(4)]
                r=project(opening,rows)
                self.assertEqual(r['minimum_balance'],min(expected))
                self.assertEqual(r['ending_balance'],expected[-1])
                first=next(({'kind':'period','id':str(i)} for i,v in enumerate(expected[1:]) if v<0),None)
                self.assertEqual(r['first_breach'],first)


if __name__ == '__main__': unittest.main()
