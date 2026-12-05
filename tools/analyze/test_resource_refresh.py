import copy
import unittest
from packages.tzaim.design.resource_lookup import review_catalog_refresh


def source():
    return {'repository':'owner/repo','revision':'a'*40,'path':'data/catalog','blob':'b'*40,'license':'MIT'}


def font():
    return {'source':source(), 'provider':{'repository':'https://github.com/google/fonts', 'metadataFile':'METADATA.pb','revision':'c'*40},'records':{'A':{'license':'OFL','category':'Sans Serif','styles':['400','1i'],'subsets':[],'designers':['D'],'verified_at':'2026-08-13'}}}


def icon():
    return {'source':source(), 'provider':{'repository':'https://github.com/phosphor-icons/core','package':'@phosphor-icons/core','reactPackage':'@phosphor-icons/react','version':'2.1.1','reactVersion':'2.1.10'},'records':{'arrow':{'component':'Arrow','codepoint':123,'categories':['a'],'tags':['a'],'published_in':1,'updated_in':2,'curated':{'role_hint':'interactive'}}}}


class RefreshTests(unittest.TestCase):
    def test_unchanged_and_no_mutation(self):
        a=font(); b=copy.deepcopy(a)
        self.assertEqual(review_catalog_refresh('font',a,b,expected_count=1)['status'],'UNCHANGED')
        self.assertEqual(a,b)

    def test_font_license_and_removed_family(self):
        a=font(); a['records']['B']=copy.deepcopy(a['records']['A']); b=font(); b['records']['A']['license']='UFL'
        out=review_catalog_refresh('font',a,b,expected_count=1)
        self.assertEqual(out['status'],'REVIEW_REQUIRED'); self.assertEqual(out['removed'],['B']); self.assertEqual(out['protected_changes'],{'A':['license']})

    def test_invalid_font_metadata(self):
        for field,value in [('license','unknown'),('styles',['foo']),('verified_at','2026-02-30')]:
            a=font(); b=font(); b['records']['A'][field]=value
            with self.assertRaises(ValueError): review_catalog_refresh('font',a,b,expected_count=1)

    def test_icon_duplicate_codepoint_is_allowed_component_is_not(self):
        a=icon(); b=icon(); b['records']['new']=dict(b['records']['arrow'],component='New')
        self.assertEqual(review_catalog_refresh('icon',a,b,expected_count=2)['added'],['new'])
        b['records']['new']['component']='Arrow'
        with self.assertRaises(ValueError): review_catalog_refresh('icon',a,b,expected_count=2)

    def test_icon_curated_loss_and_provider_change(self):
        a=icon(); b=icon(); b['records']['arrow'].pop('curated'); b['provider']['version']='2.2.0'
        out=review_catalog_refresh('icon',a,b,expected_count=1)
        self.assertTrue(out['provider_changed']); self.assertEqual(out['protected_changes'],{'arrow':['curated']})

    def test_scope_count_and_source_mismatch(self):
        a=font(); b=font()
        with self.assertRaises(ValueError): review_catalog_refresh('font',a,b,expected_count=2)
        b['source']['repository']='other/repo'
        with self.assertRaises(ValueError): review_catalog_refresh('font',a,b,expected_count=1)

    def test_top_level_metadata_change(self):
        a=font(); b=font(); b['excluded']=[{'name':'x'}]
        self.assertEqual(review_catalog_refresh('font',a,b,expected_count=1)['metadata_changed'],['excluded'])

if __name__=='__main__': unittest.main()
