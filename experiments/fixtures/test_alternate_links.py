import json
import unittest
from lxml import html
from keyed_rows import compare_keyed_rows


PAGES = {'en': 'https://example.invalid/en', 'ko': 'https://example.invalid/ko'}


def key(page, language):
    return json.dumps([page, language], ensure_ascii=False)


def document(declarations, body=''):
    links = ''.join(f'<link rel="alternate" hreflang="{lang}" href="{url}">'
                    for lang, url in declarations)
    return f'<html><head>{links}</head><body>{body}</body></html>'


def compare(documents):
    if set(documents) != set(PAGES.values()):
        raise ValueError('unobserved page')
    expected = [(key(page, lang), url) for page in PAGES.values() for lang, url in PAGES.items()]
    actual = []
    for page, source in documents.items():
        for link in html.fromstring(source).xpath('/html/head/link[@hreflang]'):
            if 'alternate' not in link.get('rel', '').lower().split():
                continue
            lang, target = link.get('hreflang'), link.get('href')
            if not lang or not target:
                raise ValueError('incomplete declaration')
            actual.append((key(page, lang), target))
    return compare_keyed_rows(expected, actual)


class AlternateLinkTests(unittest.TestCase):
    def setUp(self):
        self.docs = {page: document(PAGES.items()) for page in PAGES.values()}

    def test_complete_reciprocal_map(self):
        result = compare(self.docs)
        self.assertEqual(result, {'expected_count': 4, 'observed_count': 4,
                                  'missing': [], 'unexpected': [], 'changed': []})

    def test_missing_return_link(self):
        self.docs[PAGES['ko']] = document([('ko', PAGES['ko'])])
        self.assertEqual(compare(self.docs)['missing'], [key(PAGES['ko'], 'en')])

    def test_equal_count_wrong_target(self):
        self.docs[PAGES['ko']] = document([('en', PAGES['ko']), ('ko', PAGES['ko'])])
        r = compare(self.docs)
        self.assertEqual(r['expected_count'], r['observed_count'])
        self.assertEqual(r['changed'], [key(PAGES['ko'], 'en')])

    def test_duplicate_declaration_refuses(self):
        self.docs[PAGES['en']] = document([*PAGES.items(), ('en', PAGES['en'])])
        with self.assertRaisesRegex(ValueError, 'duplicate key'):
            compare(self.docs)

    def test_unobserved_page_refuses(self):
        del self.docs[PAGES['ko']]
        with self.assertRaisesRegex(ValueError, 'unobserved page'):
            compare(self.docs)

    def test_body_and_non_alternate_are_not_evidence(self):
        self.docs[PAGES['ko']] = '<html><head><link rel="canonical" hreflang="en" href="https://example.invalid/en"></head><body><link rel="alternate" hreflang="en" href="https://example.invalid/en"></body></html>'
        self.assertEqual(compare(self.docs)['missing'], [key(PAGES['ko'], 'en'), key(PAGES['ko'], 'ko')])

    def test_incomplete_declaration_refuses(self):
        self.docs[PAGES['ko']] = document([('en', '')])
        with self.assertRaisesRegex(ValueError, 'incomplete declaration'):
            compare(self.docs)
