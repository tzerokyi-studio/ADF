import unittest
from trace_parent import assess


class TraceParentTests(unittest.TestCase):
    def check(self, rows, complete=True, required=('child',)):
        return assess('t', 'root', required, rows, complete=complete)

    def test_complete_out_of_order(self):
        rows = [('t','child','root'), ('t','root',None), ('t','child','root')]
        self.assertEqual(self.check(rows)['verdict'], 'PASS')

    def test_missing_parent(self):
        rows = [('t','root',None), ('t','child','gap')]
        self.assertEqual(self.check(rows)['missing'], ['gap'])
        self.assertEqual(self.check(rows)['verdict'], 'FAIL')
        self.assertEqual(self.check(rows, False)['verdict'], 'UNKNOWN')

    def test_missing_required_child(self):
        self.assertEqual(self.check([('t','root',None)])['verdict'], 'FAIL')

    def test_cycles(self):
        for rows in ([('t','child','child')], [('t','child','b'), ('t','b','child')]):
            self.assertIn(('cycle','child'), self.check(rows, False)['issues'])

    def test_conflicting_parent(self):
        r = self.check([('t','child','root'), ('t','child','b')], False)
        self.assertIn(('conflicting_parent','child'), r['issues'])

    def test_wrong_root(self):
        r = self.check([('t','root','other'), ('t','child',None)], False)
        self.assertEqual(r['verdict'], 'FAIL')
        self.assertIn(('wrong_root_boundary','child'), r['issues'])

    def test_partial_and_invalid(self):
        self.assertEqual(self.check([('t','root',None),('t','child','root')],False)['verdict'], 'UNKNOWN')
        self.assertEqual(self.check([('t','child',True)])['verdict'], 'UNKNOWN')

    def test_actual_otel_propagation(self):
        from opentelemetry.context import Context
        from opentelemetry.sdk.trace import TracerProvider
        from opentelemetry.sdk.trace.export import SimpleSpanProcessor
        from opentelemetry.sdk.trace.export.in_memory_span_exporter import InMemorySpanExporter
        provider = TracerProvider()
        self.addCleanup(provider.shutdown)
        exporter = InMemorySpanExporter()
        provider.add_span_processor(SimpleSpanProcessor(exporter))
        tracer = provider.get_tracer('fixture')
        with tracer.start_as_current_span('root'):
            with tracer.start_as_current_span('child'):
                pass
            with tracer.start_as_current_span('detached', context=Context()):
                pass
        spans = {s.name:s for s in exporter.get_finished_spans()}
        def row(s):
            return (str(s.context.trace_id), str(s.context.span_id),
                    str(s.parent.span_id) if s.parent else None)
        root, child, detached = [row(spans[n]) for n in ('root','child','detached')]
        self.assertEqual(assess(root[0], root[1], [child[1]], [root,child], complete=True)['verdict'], 'PASS')
        r = assess(root[0], root[1], [detached[1]], [root,detached], complete=True)
        self.assertEqual(r['verdict'], 'FAIL')
        self.assertIn(('other_trace',detached[1]),r['issues'])
