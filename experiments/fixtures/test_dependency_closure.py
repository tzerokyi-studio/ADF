"""Scoped composition trial; not a package resolver or security scanner."""
import json
import unittest
import networkx as nx
from keyed_rows import compare_keyed_rows


def projection(root, graph, identities):
    if root not in graph:
        raise ValueError('unobserved root')
    g = nx.DiGraph(graph)
    reachable = nx.descendants(g, root) | {root}
    for node in reachable:
        if node not in graph or node not in identities or not identities[node]:
            raise ValueError('unobserved dependency or identity')
    rows = [(json.dumps(['node', node]), identities[node]) for node in reachable]
    rows += [(json.dumps(['edge', a, b]), 'present') for a, b in g.edges
             if a in reachable]
    return rows


def compare(root, reviewed, actual):
    try:
        delta = compare_keyed_rows(projection(root, *reviewed), projection(root, *actual))
    except ValueError:
        return 'UNKNOWN', None
    return ('FAIL' if any(delta[k] for k in ('missing', 'unexpected', 'changed'))
            else 'PASS'), delta


class DependencyClosureTrial(unittest.TestCase):
    def setUp(self):
        self.graph = {'app': ['lib'], 'lib': ['leaf'], 'leaf': [], 'unrelated': []}
        self.ids = {'app': 'app@1#aaa', 'lib': 'lib@1#bbb', 'leaf': 'leaf@1#ccc',
                    'unrelated': 'other@1#ddd'}

    def check(self, graph=None, ids=None):
        return compare('app', (self.graph, self.ids),
                       (self.graph if graph is None else graph,
                        self.ids if ids is None else ids))

    def test_transitive_change_with_same_direct_version(self):
        ids = self.ids | {'leaf': 'leaf@2#eee'}
        self.assertEqual(self.ids['app'], ids['app'])
        self.assertEqual(self.ids['lib'], ids['lib'])
        state, delta = self.check(ids=ids)
        self.assertEqual(state, 'FAIL')
        self.assertEqual(delta['changed'], [json.dumps(['node', 'leaf'])])

    def test_integrity_change_at_same_version(self):
        self.assertEqual(self.check(ids=self.ids | {'leaf': 'leaf@1#changed'})[0], 'FAIL')

    def test_changed_edges_with_same_reachable_nodes(self):
        graph = self.graph | {'app': ['lib', 'leaf']}
        self.assertEqual(self.check(graph=graph)[1]['unexpected'],
                         [json.dumps(['edge', 'app', 'leaf'])])

    def test_outside_closure_not_compared(self):
        self.assertEqual(self.check(ids=self.ids | {'unrelated': 'other@2#zzz'})[0], 'PASS')

    def test_missing_adjacency_or_identity(self):
        self.assertEqual(self.check(graph={'app': ['lib'], 'lib': ['leaf']})[0], 'UNKNOWN')
        self.assertEqual(self.check(ids={'app': 'aaa', 'lib': 'bbb'})[0], 'UNKNOWN')

    def test_cycle_and_reordering(self):
        graph = {'app': ['lib', 'leaf'], 'lib': ['app'], 'leaf': []}
        other = {'leaf': [], 'lib': ['app'], 'app': ['leaf', 'lib']}
        self.assertEqual(compare('app', (graph, self.ids), (other, self.ids))[0], 'PASS')

    def test_removed_dependency(self):
        state, delta = self.check(graph=self.graph | {'lib': []})
        self.assertEqual(state, 'FAIL')
        self.assertIn(json.dumps(['node', 'leaf']), delta['missing'])

    def test_independent_reachability(self):
        want = {self.ids[k] for k in ('app', 'lib', 'leaf')}
        rows = projection('app', self.graph, self.ids)
        self.assertEqual({v for k, v in rows if json.loads(k)[0] == 'node'}, want)
