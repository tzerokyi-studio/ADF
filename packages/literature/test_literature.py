import unittest
from dataclasses import replace
from urllib.parse import urlparse, parse_qs
from literature import Record, abstract, search_page, query_url, reconcile, check_citation

LECUN = Record('https://pubmed.ncbi.nlm.nih.gov/26017442/', 'Deep learning', 2015, 'Yann LeCun', '10.1038/nature14539', '26017442', 'review')
NATURE = replace(LECUN, source='https://www.nature.com/articles/nature14539', doi='https://doi.org/10.1038/NATURE14539', pmid='')
SILVER = Record('https://pubmed.ncbi.nlm.nih.gov/26819042/', 'Mastering the game of Go with deep neural networks and tree search', 2016, 'David Silver', '10.1038/nature16961', '26819042', 'article')
GOOGLE = replace(SILVER, source='https://research.google/pubs/mastering-the-game-of-go-with-deep-neural-networks-and-tree-search/', pmid='')

class LiteratureTests(unittest.TestCase):
    def test_actual_metadata_reconciliation(self):
        result = reconcile([LECUN,NATURE,SILVER,GOOGLE])
        self.assertEqual(sorted(map(len,result['groups'])),[2,2])
        self.assertFalse(result['conflicts'])
        self.assertFalse(result['possible_duplicates'])
        self.assertEqual(check_citation(NATURE,LECUN),'PASS')
        self.assertEqual(check_citation(GOOGLE,SILVER),'PASS')

    def test_no_false_merge(self):
        ambiguous = replace(LECUN,doi='',pmid='',source='synthetic:ambiguous')
        result = reconcile([LECUN,ambiguous])
        self.assertEqual(len(result['groups']),2)
        self.assertEqual(result['possible_duplicates'],((0,1),))
        self.assertEqual(check_citation(ambiguous,LECUN),'UNKNOWN')

    def test_conflict_and_bad_citations(self):
        bad = replace(NATURE, year=2020)
        self.assertEqual(reconcile([LECUN,bad])['conflicts'],(0,))
        self.assertEqual(check_citation(bad,LECUN),'FAIL')
        self.assertEqual(check_citation(replace(NATURE,doi=SILVER.doi),LECUN),'FAIL')
        bridge = replace(NATURE, pmid=SILVER.pmid)
        result = reconcile([LECUN,SILVER,bridge])
        self.assertEqual(len(result['groups']),1)
        self.assertEqual(result['conflicts'],(0,))

    def test_abstract(self):
        self.assertEqual(abstract({'model':[1,3],'A':[0],'learns':[2]}),'A model learns model')
        self.assertEqual(abstract(None),'')
        for bad in [{'x':[0],'y':[0]},{'x':[1]},{'x':[-1]}]:
            with self.assertRaises(ValueError): abstract(bad)

    def test_page_and_query(self):
        query='deep learning[tiab] AND 2015:2016[dp]'
        p=parse_qs(urlparse(query_url('pubmed',query,limit=5,page=2)).query)
        self.assertEqual(p['term'],[query]); self.assertEqual(p['retstart'],['5'])
        p=parse_qs(urlparse(query_url('openalex','deep learning',filters='publication_year:2015-2016')).query)
        self.assertEqual(p['filter'],['publication_year:2015-2016'])
        self.assertEqual(search_page('pubmed',{'esearchresult':{'count':'100','idlist':['26017442']}}),(100,('26017442',)))
        self.assertEqual(search_page('openalex',{'meta':{'count':8},'results':[{'id':'W123'}]}),(8,('W123',)))
        with self.assertRaises(ValueError): search_page('openalex',{'meta':{'count':0},'results':[{'id':'W123'}]})
        with self.assertRaises(ValueError): query_url('pubmed',query,filters='ignored')

if __name__ == '__main__': unittest.main()
