import json
import unittest

from rdflib import Graph, Literal, Namespace, URIRef, RDF
from rdflib.compare import isomorphic


SCHEMA = Namespace('https://schema.org/')
ITEM = URIRef('https://example.invalid/item')
OFFER = URIRef('https://example.invalid/offer')
CONTEXT = {'s': str(SCHEMA), 'offer': {'@id': 's:offers', '@type': '@id'}}


def document(price='1000', currency='KRW', item=str(ITEM), offer=str(OFFER)):
    return {'@context': CONTEXT, '@graph': [
        {'@id': item, '@type': 's:Product', 's:name': 'Sample', 'offer': offer},
        {'@id': offer, '@type': 's:Offer', 's:price': price, 's:priceCurrency': currency},
    ]}


def expected():
    g = Graph()
    for triple in [(ITEM, RDF.type, SCHEMA.Product), (ITEM, SCHEMA.name, Literal('Sample')),
                   (ITEM, SCHEMA.offers, OFFER), (OFFER, RDF.type, SCHEMA.Offer),
                   (OFFER, SCHEMA.price, Literal('1000')), (OFFER, SCHEMA.priceCurrency, Literal('KRW'))]:
        g.add(triple)
    return g


def parse_fixture(data):
    return Graph().parse(data=json.dumps(data), format='json-ld')


class JsonLdFactsTests(unittest.TestCase):
    def test_expected_facts(self):
        self.assertTrue(isomorphic(expected(), parse_fixture(document())))

    def test_alias_and_order_preserve_meaning(self):
        data = document()
        data['@context'] = {'x': str(SCHEMA), 'deal': {'@id': 'x:offers', '@type': '@id'}}
        data['@graph'] = [
            {'@id': str(OFFER), 'x:priceCurrency': 'KRW', 'x:price': '1000', '@type': 'x:Offer'},
            {'deal': str(OFFER), 'x:name': 'Sample', '@type': 'x:Product', '@id': str(ITEM)},
        ]
        self.assertTrue(isomorphic(expected(), parse_fixture(data)))

    def test_valid_json_wrong_price(self):
        actual = parse_fixture(document(price='2000'))
        self.assertEqual(len(actual), len(expected()))
        self.assertFalse(isomorphic(expected(), actual))
        self.assertIn((OFFER, SCHEMA.price, Literal('2000')), actual)

    def test_valid_json_wrong_currency_or_subject(self):
        for data in (document(currency='USD'), document(item='https://example.invalid/other')):
            self.assertFalse(isomorphic(expected(), parse_fixture(data)))

    def test_string_is_not_a_link(self):
        data = document()
        data['@context'] = {'s': str(SCHEMA), 'offer': 's:offers'}
        actual = parse_fixture(data)
        self.assertIn((ITEM, SCHEMA.offers, Literal(str(OFFER))), actual)
        self.assertFalse(isomorphic(expected(), actual))

    def test_missing_or_extra_fact(self):
        data = document()
        del data['@graph'][1]['s:priceCurrency']
        self.assertFalse(isomorphic(expected(), parse_fixture(data)))
        data = document()
        data['@graph'][0]['s:description'] = 'Unexpected'
        self.assertFalse(isomorphic(expected(), parse_fixture(data)))
