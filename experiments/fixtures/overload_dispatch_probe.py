import unittest


class DispatchProbe(unittest.TestCase):
    def test_merged_required_fields_do_not_prove_a_matching_variant(self):
        variants = [{'target', 'file'}, {'target', 'url'}]
        payload = {'target': 'demo'}
        self.assertTrue(set.intersection(*variants) <= payload.keys())
        self.assertFalse(any(required <= payload.keys() for required in variants))

    def test_execution_failure_is_not_signature_mismatch(self):
        effects = []

        def first():
            effects.append('write')
            raise RuntimeError('response lost after write')

        def second():
            effects.append('write')
            return 'ok'

        for handler in (first, second):
            try:
                handler()
                break
            except RuntimeError:
                continue
        self.assertEqual(effects, ['write', 'write'])
        effects.clear()
        with self.assertRaises(RuntimeError):
            first()
        self.assertEqual(effects, ['write'])


if __name__ == '__main__':
    unittest.main(verbosity=2)
