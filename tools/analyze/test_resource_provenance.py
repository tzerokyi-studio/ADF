import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from packages.tzaim.design import resource_lookup as resource


class CatalogProvenanceTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        patcher = patch.object(resource, 'ROOT', self.root)
        patcher.start()
        self.addCleanup(patcher.stop)
        self.source = {'repository': 'owner/repo', 'revision': 'a'*40,
                       'path': 'data/a.csv', 'blob': 'b'*40, 'license': 'MIT'}

    def write(self, kind, data):
        path = self.root / resource.FILES[kind]
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(data), encoding='utf-8')

    def test_recorded_source_not_live_verification(self):
        self.write('style', {'source':self.source,'authority':'optional','styles':{'a':{}}})
        out = resource.catalog_provenance('style')
        self.assertEqual(out['status'], 'RECORDED_ONLY')
        self.assertEqual(out['blobs'], {'data/a.csv':'b'*40})
        self.assertEqual(out['count'], 1)

    def test_source_shapes(self):
        for field in ('paths', 'files'):
            s = {k:v for k,v in self.source.items() if k not in ('path','blob')}
            s[field] = [{'path':'data/a.csv','blob':'b'*40}]
            self.assertEqual(resource._source_pins(s)['blobs'], {'data/a.csv':'b'*40})

    def test_reject_invalid_source(self):
        for delta in ({'revision':'main'},{'path':'../bad'},{'blob':'bad'}, {'license':''}, {'files':[]}):
            with self.subTest(delta=delta), self.assertRaises(ValueError):
                resource._source_pins(dict(self.source, **delta))

    def test_duplicate_json_keys(self):
        with self.assertRaisesRegex(ValueError, 'duplicate JSON key'):
            json.loads('{"records":{"x":{},"x":{}}}', object_pairs_hook=resource._unique_object)

    def test_duplicate_source_paths_and_bad_records(self):
        s = {k:v for k,v in self.source.items() if k not in ('path','blob')}
        s['files'] = [{'path':'a','blob':'b'*40}]*2
        with self.assertRaises(ValueError):
            resource._source_pins(s)
        for rows in ({}, {'':{}}, {'x':[]}, []):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                resource._checked_records(rows)

    def test_duplicate_product_identity(self):
        facet = {'id':'f','owners':[],'decision':'','observe':'','products':[{'name':'same'},{'name':'same'}]}
        self.write('product', {'source':self.source,'facets':[facet],'authority':'optional','source_action_disposition':{}})
        with self.assertRaisesRegex(ValueError,'duplicate product identity'):
            resource.catalog_provenance('product')


if __name__ == '__main__':
    unittest.main()
