import unittest
from dependency_paths import count_paths


class PathTests(unittest.TestCase):
    def test_diamond_duplicate_links_and_exclusion(self):
        g={'root':['a','b'],'a':['leaf','leaf'],'b':['leaf'],'leaf':[]}
        self.assertEqual(count_paths(g,'root','leaf',complete=True)['count'],3)
        self.assertEqual(count_paths(g,'root','leaf',complete=True,excluded=['a'])['count'],1)
        self.assertEqual(count_paths(g,'root','leaf',complete=True,excluded=['leaf'])['count'],0)

    def test_exponential_without_enumeration(self):
        g={'0':[]}
        for i in range(1,80):
            g[str(i)]=[str(i-1),str(i-1)]
        result=count_paths(g,'79','0',complete=True,limit=1000)
        self.assertEqual(result,dict(state='ABOVE_LIMIT',count=None,lower_bound=1001))

    def test_unknown_and_exact_zero(self):
        for g in ({'a':['missing'],'b':[]},{'a':['b'],'b':['a']}):
            self.assertEqual(count_paths(g,'a','b',complete=True)['state'],'UNKNOWN')
        g={'a':[],'b':[]}
        self.assertEqual(count_paths(g,'a','b',complete=False)['state'],'UNKNOWN')
        self.assertEqual(count_paths(g,'a','b',complete=True)['count'],0)
        self.assertEqual(count_paths(g,'a','a',complete=True)['count'],1)


    def test_priority_inheritance(self):
        from dependency_paths import inherited_priorities
        g={'r':['a','b'],'a':['leaf'],'b':['leaf'],'leaf':[],'other':[]}
        self.assertEqual(inherited_priorities(g,{'r':4,'a':7,'other':2},complete=True),
            dict(state='OBSERVED',priorities={'r':4,'a':7,'b':4,'leaf':7,'other':2}))
        self.assertEqual(inherited_priorities(g,{},complete=False)['state'],'UNKNOWN')
        self.assertEqual(inherited_priorities({'a':['a']},{'a':1},complete=True)['state'],'UNKNOWN')
        with self.assertRaises(ValueError):
            inherited_priorities(g,{'r':-1},complete=True)

    def test_verified_closure_cut(self):
        from dependency_paths import closure_cut
        g={'r':['a','b'],'a':['leaf'],'b':['leaf'],'leaf':[],'other':[]}
        answer=closure_cut(g,['r'],['a'],complete=True)
        self.assertEqual(set(answer['required']),{'r','b'})
        self.assertEqual(answer['required'][-1],'r')
        self.assertEqual(answer['cuts'],['a','leaf'])
        self.assertEqual(closure_cut(g,['r'],['r'],complete=True)['required'],[])
        self.assertEqual(closure_cut(g,['r'],[],complete=False)['state'],'UNKNOWN')
        self.assertEqual(closure_cut({'a':['a']},['a'],[],complete=True)['state'],'UNKNOWN')
