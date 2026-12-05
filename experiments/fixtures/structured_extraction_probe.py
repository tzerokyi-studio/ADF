"""Bounded quiz-text coverage experiment; no LLM, production parser or OCR."""
import re
import unittest

HEADER = re.compile(r'(?m)^([0-9]+)\. ')
BODY = re.compile(r'([0-9]+)\. ([^\n]+)\nA\. ([^\n]+)\nB\. ([^\n]+)\nC\. ([^\n]+)\nD\. ([^\n]+)\nAnswer: ([A-D])\s*\Z')


def extract(text, expected_ids, fallback=None):
    """Caller supplies independently established IDs; fallback is a test double."""
    if len(set(expected_ids)) != len(expected_ids) or not expected_ids:
        raise ValueError('invalid expected inventory')
    anchors = list(HEADER.finditer(text))
    out, unresolved, calls = {}, [], []
    if not anchors or text[:anchors[0].start()].strip():
        unresolved.append('unaccounted_prefix')
    observed = [a[1] for a in anchors]
    for i, anchor in enumerate(anchors):
        key = anchor[1]
        if key not in expected_ids or observed.count(key) != 1:
            unresolved.append(key)
            continue
        end = anchors[i+1].start() if i+1 < len(anchors) else len(text)
        raw = text[anchor.start():end]
        m = BODY.fullmatch(raw)
        if m:
            out[key] = m.groups()[1:]
            continue
        if fallback is not None:
            calls.append(key)
            try:
                proposal = fallback(key, raw)
            except Exception:
                proposal = None
            allowed = BODY.fullmatch(raw.replace('\nCorrect: ', '\nAnswer: '))
            if allowed and proposal == (key, allowed.groups()[1:]):
                out[key] = proposal[1]
                continue
        unresolved.append(key)
    unresolved.extend(k for k in expected_ids if k not in observed)
    return out, sorted(set(unresolved)), calls


def item(key, answer='Answer: A'):
    return f'{key}. Which sample is correct?\nA. first\nB. second\nC. third\nD. fourth\n{answer}\n'


def mock_repair(key, raw):
    m = BODY.fullmatch(raw.replace('\nCorrect: ', '\nAnswer: '))
    return (key, m.groups()[1:]) if m else None


class Probe(unittest.TestCase):
    def test_complete(self):
        self.assertEqual(extract(item('1')+item('2'), ['1','2'])[1:], ([], []))

    def test_unmatched_item(self):
        out, gaps, calls = extract(item('1')+item('2','Correct: B'), ['1','2'])
        self.assertEqual(list(out), ['1'])
        self.assertEqual(gaps, ['2'])
        self.assertEqual(calls, [])

    def test_selective_repair(self):
        out, gaps, calls = extract(item('1')+item('2','Correct: B')+item('3'), ['1','2','3'], mock_repair)
        self.assertEqual(list(out), ['1','2','3'])
        self.assertEqual(out['2'][-1], 'B')
        self.assertEqual((gaps,calls), ([],['2']))

    def test_wrong_identity_and_hallucination(self):
        raw = item('1','Correct: B')
        for bad in (lambda k,r: ('2',mock_repair(k,r)[1]), lambda k,r: (k,(*mock_repair(k,r)[1][:-1],'C')), lambda k,r: None):
            with self.subTest(bad=bad):
                self.assertEqual(extract(raw,['1'],bad), ({},['1'],['1']))

    def test_duplicate(self):
        self.assertEqual(extract(item('1')*2,['1'],mock_repair), ({},['1'],[]))

    def test_missing_inventory(self):
        self.assertEqual(extract(item('1'),['1','2'])[1], ['2'])

    def test_extra_id(self):
        self.assertEqual(extract(item('1')+item('3'),['1'])[1], ['3'])

    def test_unaccounted_text(self):
        self.assertIn('unaccounted_prefix',extract('orphan\n'+item('1'),['1'])[1])
        self.assertEqual(extract(item('1')+'unknown suffix\n',['1'])[1], ['1'])

    def test_wrong_labels(self):
        self.assertEqual(extract(item('1').replace('B. second','A. second'),['1'])[1], ['1'])

    def test_failure(self):
        def broken(k,r): raise RuntimeError('provider unavailable')
        self.assertEqual(extract(item('1','Correct: B'),['1'],broken), ({},['1'],['1']))

    def test_invalid_inventory(self):
        with self.assertRaises(ValueError): extract(item('1'),['1','1'])


if __name__ == '__main__': unittest.main()
