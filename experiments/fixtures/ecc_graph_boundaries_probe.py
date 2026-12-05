from fractions import Fraction as F
import unittest
import networkx as nx


def rank(graph, mutuals, targets, engagement, *, expand_targets):
    if set(mutuals) & set(targets):
        raise ValueError('base mutual/target roles overlap')
    decay, alpha, beta = F(1, 2), F(3, 10), F(1, 5)

    def reach(node, offset):
        distances = nx.single_source_shortest_path_length(graph, node)
        return sum(weight * decay ** (distances[target] + offset)
                   for target, weight in targets.items() if target in distances)

    result = {}
    for mutual in mutuals:
        neighbors = set(graph.successors(mutual)) - set(mutuals)
        if not expand_targets:
            neighbors -= set(targets)
        extended = reach(mutual, -1) + alpha * sum(reach(n, 0) for n in neighbors)
        result[mutual] = extended * (1 + beta * engagement[mutual])
    return result


class GraphBoundaries(unittest.TestCase):
    def setUp(self):
        self.graph = nx.DiGraph([('m1', 't1'), ('m1', 'x'), ('x', 't2'),
                                 ('m2', 't2'), ('m2', 'y'), ('y', 't1')])
        self.targets = {'t1': 4, 't2': 2}
        self.engagement = {'m1': 0, 'm2': 1}

    def test_expansion_policy_can_reverse_ranking(self):
        args = self.graph, ['m1', 'm2'], self.targets, self.engagement
        self.assertEqual(rank(*args, expand_targets=True), {'m1': F(13, 2), 'm2': F(156, 25)})
        self.assertEqual(rank(*args, expand_targets=False), {'m1': F(53, 10), 'm2': F(138, 25)})

    def test_overlap_requires_explicit_semantics(self):
        with self.assertRaises(ValueError):
            rank(self.graph, ['t1'], self.targets, {'t1': 0}, expand_targets=True)

    def test_missing_edge_does_not_prove_no_real_path(self):
        self.graph.remove_edge('x', 't2')
        self.assertFalse(nx.has_path(self.graph, 'm1', 't2'))
        self.graph.add_edge('x', 't2')
        self.assertTrue(nx.has_path(self.graph, 'm1', 't2'))

    def test_missing_signals_leave_order_unresolved(self):
        observed, unobserved, competitor = 75, 25, 85
        self.assertLess(observed, competitor)
        self.assertGreater(observed + unobserved, competitor)


if __name__ == '__main__':
    unittest.main()
