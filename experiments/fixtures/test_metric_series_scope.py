import json
import unittest

from keyed_rows import compare_keyed_rows
from opentelemetry.sdk.metrics import MeterProvider
from opentelemetry.sdk.metrics.export import InMemoryMetricReader


class MetricSeriesScopeTests(unittest.TestCase):
    def setUp(self):
        self.reader = InMemoryMetricReader()
        self.provider = MeterProvider(metric_readers=[self.reader])
        self.addCleanup(self.provider.shutdown)
        self.counter = self.provider.get_meter('fixture').create_counter('requests')

    def read(self):
        resources = self.reader.get_metrics_data().resource_metrics
        self.assertEqual(len(resources), 1)
        scopes = resources[0].scope_metrics
        self.assertEqual(len(scopes), 1)
        self.assertEqual(scopes[0].scope.name, 'fixture')
        metrics = scopes[0].metrics
        self.assertEqual(len(metrics), 1)
        self.assertEqual(metrics[0].name, 'requests')
        return [(json.dumps(sorted(p.attributes.items()), ensure_ascii=False), p.value)
                for p in metrics[0].data.data_points]

    def expected(self, rows):
        return [(json.dumps(sorted(attrs.items()), ensure_ascii=False), value)
                for attrs, value in rows]

    def assert_rows(self, expected, actual):
        diff = compare_keyed_rows(self.expected(expected), actual)
        self.assertFalse(diff['missing'] or diff['unexpected'] or diff['changed'])

    def test_actual_series_cross_product(self):
        rows = [({'route': r, 'status': s}, 1) for r in ('a', 'b') for s in ('ok', 'bad')]
        for attrs, value in rows:
            self.counter.add(value, attrs)
        self.assert_rows(rows, self.read())
        self.assertEqual(len(self.read()), 4)
        self.assertGreater(len(self.read()), 3)
        self.assertEqual(len({a['route'] for a, _ in rows}), 2)
        self.assertEqual(len({a['status'] for a, _ in rows}), 2)

    def test_repeat_and_attribute_order(self):
        self.counter.add(1, {'route':'a', 'status':'ok'})
        self.counter.add(2, {'status':'ok', 'route':'a'})
        self.assert_rows([({'route':'a', 'status':'ok'}, 3)], self.read())
        self.assertEqual(len(self.read()), 1)

    def test_absent_vs_empty_attribute(self):
        self.counter.add(1, {})
        self.counter.add(1, {'route':''})
        self.assert_rows([({},1), ({'route':''},1)], self.read())

    def test_same_count_different_series(self):
        self.counter.add(1, {'route':'a'})
        self.counter.add(1, {'route':'unexpected'})
        diff = compare_keyed_rows(self.expected([({'route':'a'},1), ({'route':'b'},1)]), self.read())
        self.assertEqual(diff['expected_count'], diff['observed_count'])
        self.assertEqual((len(diff['missing']), len(diff['unexpected'])), (1,1))

    def test_same_identity_different_value(self):
        self.counter.add(2, {'route':'a'})
        diff = compare_keyed_rows(self.expected([({'route':'a'},1)]), self.read())
        self.assertEqual(len(diff['changed']), 1)
        self.assertEqual(len(self.read()), 1)


if __name__ == '__main__':
    unittest.main()
