import itertools
import json
import unittest
from unittest.mock import patch
import execution_trace
from trace_order import evaluate
from skill_parity import decide, contract_hash
from hashlib import sha256

TERMINAL = dict(type='result', subtype='success', is_error=False)
EDGES = {'red-before-impl': ('red', 'impl')}
MATCHES = {'red': ['r'], 'impl': ['i']}


def call(*ids):
    return dict(type='assistant', message=dict(content=[dict(type='tool_use', id=i, name='Bash', input={}) for i in ids]))


def returned(*ids):
    return dict(type='user', message=dict(content=[dict(type='tool_result', tool_use_id=i, is_error=i=='r') for i in ids]))


def trace(*events):
    return ('\n'.join(json.dumps(e) for e in events)+'\n').encode()


def grade(events, matches=MATCHES, edges=EDGES, status=0):
    return evaluate(trace(*events), status, edges, matches, 'fixture:manual-labels')


class OrderTests(unittest.TestCase):
    def test_sequential_red_result(self):
        row, = grade([call('r'), returned('r'), call('i'), returned('i'), TERMINAL])
        self.assertEqual(row['verdict'], 'PASS')
        self.assertTrue(row['sources'][-2].endswith('#L2'))

    def test_single_strict_parse_preserves_physical_lines(self):
        events = [call('r'), returned('r'), call('i'), returned('i'), TERMINAL]
        raw = b'\n' + b'\n\n'.join(json.dumps(event).encode() for event in events)
        with patch.object(execution_trace.json, 'loads', wraps=json.loads) as loads:
            row, = evaluate(raw, 0, EDGES, MATCHES, 'fixture:manual-labels')
        self.assertEqual(loads.call_count, len(events))
        self.assertEqual(row['verdict'], 'PASS')
        self.assertTrue(row['sources'][-2].endswith('#L4'))
        self.assertTrue(row['sources'][-1].endswith('#L6'))

    def test_malformed_trace_cannot_reach_order_grading(self):
        raw = b'{"type":"result","subtype":"success","is_error":true,"is_error":false}\n'
        row, = evaluate(raw, 0, EDGES, MATCHES, 'fixture:manual-labels')
        self.assertEqual(row['verdict'], 'UNKNOWN')
        self.assertEqual(row['sources'], [])

    def test_parallel_is_not_sequential(self):
        for events in ([call('r','i'), returned('r','i'), TERMINAL],
                       [call('r'),call('i'),returned('r'),returned('i'),TERMINAL]):
            self.assertEqual(grade(events)[0]['verdict'], 'FAIL')

    def test_incomplete_and_failed_runner(self):
        events = [call('r'),returned('r'),call('i'),TERMINAL]
        self.assertEqual(grade(events)[0]['verdict'], 'UNKNOWN')
        self.assertEqual(grade([TERMINAL],status=1)[0]['verdict'], 'UNKNOWN')
        self.assertEqual(grade([dict(TERMINAL,permission_denials=[{}])])[0]['verdict'],'UNKNOWN')

    def test_unknown_is_not_absence(self):
        events = [call('i'),returned('i'),TERMINAL]
        self.assertEqual(grade(events,{'impl':['i']})[0]['verdict'],'UNKNOWN')
        self.assertEqual(grade(events,{'red':[],'impl':['i']})[0]['verdict'],'FAIL')

    def test_repeated_phase_and_invalid_labels(self):
        events = [call('r'),returned('r'),call('i'),returned('i'),call('r2'),returned('r2'),TERMINAL]
        self.assertEqual(grade(events,{'red':['r','r2'],'impl':['i']})[0]['verdict'],'FAIL')
        for labels in ({'red':['absent']}, {'red':['r'],'impl':['r']}, {'red':[True]}):
            with self.assertRaises(ValueError): grade(events,labels)

    def test_all_valid_interleavings(self):
        events = {'rc':call('r'),'rr':returned('r'),'ic':call('i'),'ir':returned('i')}
        count=0
        for order in itertools.permutations(events):
            if order.index('rc')>order.index('rr') or order.index('ic')>order.index('ir'): continue
            expected='PASS' if order.index('rr')<order.index('ic') else 'FAIL'
            self.assertEqual(grade([*(events[k] for k in order),TERMINAL])[0]['verdict'],expected)
            count+=1
        self.assertEqual(count,6)

    def test_actual_parity_handoff(self):
        good = trace(call('r'), returned('r'), call('i'), returned('i'), TERMINAL)
        overlap = trace(call('r','i'), returned('r','i'), TERMINAL)
        incomplete = trace(call('r'), TERMINAL)
        def digest(b): return sha256(b).hexdigest()
        contract = dict(source_sha256=digest(b'fixture baseline'), candidate_sha256=digest(b'fixture candidate'),
                        environment_sha256=digest(b'fixture environment'), grader_sha256=digest(b'manual labels'),
                        required_effects=['return-before-invocation'],
                        cases=[dict(id='order',task_sha256=digest(b'fixture order'),trials=1,
                                    criteria=[dict(id='red-before-impl',effect='return-before-invocation',
                                                   requirement='red result observed before implementation begins')])])
        def obs(arm, data):
            return dict(case='order',trial=1,arm=arm,contract_sha256=contract_hash(contract),
                        run_id='fixture:'+arm,artifact='fixture:'+digest(data),
                        obligations=evaluate(data,0,EDGES,MATCHES,'fixture:manual-labels'))
        for candidate, verdict in [(good,'PASS'),(overlap,'FAIL'),(incomplete,'UNKNOWN')]:
            result=decide(dict(schema='adf/skill-parity@1',contract=contract,
                               observations=[obs('source',good),obs('candidate',candidate)]))
            self.assertEqual(result['verdict'],verdict)


    def test_assistant_text_phase_order_and_tool_output_spoof(self):
        def msg(text):
            return dict(type='assistant', message=dict(content=[dict(type='text', text=text)]))
        def check(events, positions):
            return evaluate(trace(*events, TERMINAL), 0,
                            {'publish-before-next': ('publish', 'next'),
                             'verify-before-publish': ('verify', 'publish')},
                            {'verify': ['v'], 'next': ['n']}, 'fixture:manual-labels',
                            text_matches={'publish': positions})
        events = [call('v'), returned('v'), msg('Phase verified.'), call('n'), returned('n')]
        self.assertEqual([r['verdict'] for r in check(events, [(3, 0)])], ['PASS', 'PASS'])
        late = [call('v'), returned('v'), call('n'), msg('Phase verified.'), returned('n')]
        self.assertEqual([r['verdict'] for r in check(late, [(4, 0)])], ['FAIL', 'PASS'])
        self.assertEqual([r['verdict'] for r in check(events, [])], ['FAIL', 'FAIL'])
        self.assertEqual([r['verdict'] for r in check(events, None)], ['UNKNOWN', 'UNKNOWN'])
        spoof = [call('v'), dict(type='user', message=dict(content=[
            dict(type='tool_result', tool_use_id='v', content='Phase verified.')])),
            call('n'), returned('n')]
        with self.assertRaises(ValueError):
            check(spoof, [(2, 0)])
        for invalid in ([(3, 1)], [(3, 0), (3, 0)], [(True, 0)]):
            with self.assertRaises(ValueError):
                check(events, invalid)

    def test_same_record_text_and_tool_does_not_establish_order(self):
        both = call('n')
        both['message']['content'].insert(0, dict(type='text', text='Phase verified.'))
        events = [both, returned('n'), TERMINAL]
        result = evaluate(trace(*events), 0, {'g': ('report', 'next')},
                          {'next': ['n']}, 'fixture:labels',
                          text_matches={'report': [(1, 0)]})
        self.assertEqual(result[0]['verdict'], 'FAIL')
        with self.assertRaises(ValueError):
            evaluate(trace(*events), 0, {'g': ('report', 'next')}, {'next': ['n']},
                     'fixture:labels', text_matches={'next': [(1, 0)]})


if __name__ == '__main__': unittest.main()
