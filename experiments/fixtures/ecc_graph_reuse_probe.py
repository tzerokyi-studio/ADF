"""Bounded source-formula experiment, not a live social-network ranking tool."""
from collections import deque
from fractions import Fraction as F
import unittest
import networkx as nx


EDGES = [('m1', 't1'), ('m1', 'p'), ('p', 't1'), ('p', 't2'),
         ('m2', 't2'), ('m2', 'q'), ('q', 't2'), ('t3', 'm1')]
MUTUALS = {'m1', 'm2'}
WEIGHTS = {'t1': F(2), 't2': F(4), 't3': F(8)}
DECAY, ALPHA, BETA = F(1, 2), F(3, 10), F(1, 5)
ENGAGEMENT = {'m1': F(1, 2), 'm2': F(1, 4)}
GRAPH = nx.DiGraph(EDGES)


def bfs(start):
    """Independent small oracle for path length on the frozen edge fixture."""
    distances, queue = {start: 0}, deque([start])
    while queue:
        here = queue.popleft()
        for a, b in EDGES:
            if a == here and b not in distances:
                distances[b] = distances[here] + 1
                queue.append(b)
    return distances


def score(m, distances, neighbors):
    """Evaluate the three source equations over disjoint target/mutual sets."""
    def contribution(start, offset):
        d = distances(start)
        return sum((w * DECAY ** (d[t] + offset) for t, w in WEIGHTS.items()
                    if t in d), F(0))
    base = contribution(m, -1)
    extended = base + ALPHA * sum((contribution(n, 0) for n in neighbors(m)
                                  if n not in MUTUALS), F(0))
    return base, extended, extended * (1 + BETA * ENGAGEMENT[m])


class GraphReuseTests(unittest.TestCase):
    def test_provider_paths_and_source_formula(self):
        actual = lambda n: dict(nx.single_source_shortest_path_length(GRAPH, n))
        for n in GRAPH:
            self.assertEqual(actual(n), bfs(n))
        oracle_neighbors = lambda n: {b for a, b in EDGES if a == n}
        for m in MUTUALS:
            self.assertEqual(score(m, actual, GRAPH.successors), score(m, bfs, oracle_neighbors))
        self.assertEqual(score('m1', actual, GRAPH.successors), (F(4), F(11, 2), F(121, 20)))
        self.assertEqual(score('m2', actual, GRAPH.successors), (F(4), F(29, 5), F(609, 100)))

    def test_direction_and_missing_graph_coverage(self):
        self.assertFalse(nx.has_path(GRAPH, 'm1', 't3'))
        self.assertTrue(nx.has_path(GRAPH, 't3', 'm1'))
        augmented = GRAPH.copy()
        augmented.add_edge('p', 't3')
        self.assertTrue(nx.has_path(augmented, 'm1', 't3'))

    def test_overlap_boundary(self):
        self.assertEqual(F(2) * DECAY ** -1, F(4))


if __name__ == '__main__':
    unittest.main()
