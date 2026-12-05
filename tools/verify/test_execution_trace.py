import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from execution_trace import check
from skill_parity import contract_hash, decide

TERMINAL = dict(type='result', subtype='success', is_error=False)
CALL = dict(type='assistant', message=dict(content=[dict(type='tool_use', id='test', name='Bash', input={})]))


def returned(key='test', error=False):
    return dict(type='user', message=dict(content=[dict(type='tool_result', tool_use_id=key, is_error=error)]))


def trace(*events):
    return ('\n'.join(json.dumps(e) for e in events) + '\n').encode()


CASES = {
    'terminal error': (trace(dict(type='result', subtype='error_max_turns', is_error=True)), False),
    'missing terminal': (trace(CALL), False),
    'implicit success': (trace(dict(type='result', subtype='success')), False),
    'stale terminal': (trace(TERMINAL, CALL), False),
    'permission denial': (trace(dict(TERMINAL, permission_denials=[dict(tool_name='Read')])), False),
    'pending tool': (trace(CALL, TERMINAL), False),
    'unmatched return': (trace(returned('unknown'), TERMINAL), False),
    'malformed event': (b'null\n', False),
    'invalid JSON': (b'not JSON\n', False),
    'null assistant message': (trace(dict(type='assistant', message=None), TERMINAL), False),
    'array assistant message': (trace(dict(type='assistant', message=[]), TERMINAL), False),
    'null assistant content': (trace(dict(type='assistant', message=dict(content=None)), TERMINAL), False),
    'object assistant content': (trace(dict(type='assistant', message=dict(content=dict(type='tool_use', id='hidden'))), TERMINAL), False),
    'null user message': (trace(dict(type='user', message=None), TERMINAL), False),
    'null content block': (trace(dict(type='assistant', message=dict(content=[None])), TERMINAL), False),
    'terminal only': (trace(TERMINAL), True),
    'paired tool': (trace(CALL, returned(), TERMINAL), True),
    'returned red probe': (trace(CALL, returned(error=True), TERMINAL), True),
    'duplicate call': (trace(CALL, returned(), CALL, returned(), TERMINAL), False),
    'duplicate return': (trace(CALL, returned(), returned(), TERMINAL), False),
    'invalid denials': (trace(dict(TERMINAL, permission_denials=None)), False),
    'dialogue': (trace(dict(type='user', message=dict(content='question')), TERMINAL), True),
}
EXTRA = {
    'duplicate terminal': trace(TERMINAL, TERMINAL),
    'contradictory duplicate key': b'{"type":"result","subtype":"success","is_error":true,"is_error":false}\n',
    'nonfinite number': b'{"type":"result","subtype":"success","is_error":false,"value":1e999}\n',
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


class ExecutionTraceTests(unittest.TestCase):
    def test_known_answers(self):
        for name, (data, expected) in CASES.items():
            with self.subTest(name=name):
                self.assertEqual(check(data, 0) is None, expected)

    def test_strict_boundary(self):
        for name, data in EXTRA.items():
            with self.subTest(name=name):
                self.assertIsNotNone(check(data, 0))
        for data in (b'\xff', b'['*150 + b']'*150):
            self.assertIsNotNone(check(data, 0))
        self.assertIsNotNone(check(trace(TERMINAL), 1))
        self.assertIsNotNone(check(trace(TERMINAL), True))
        self.assertIsNotNone(check(trace(TERMINAL), -9))

    def test_malformed_result_id(self):
        self.assertEqual(check(trace(CALL, returned([]), TERMINAL), 0), 'unmatched tool result')

    def test_cli_does_not_echo_trace(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / 'trace.jsonl'
            for data, status, decision in ((trace(TERMINAL), 0, 'ELIGIBLE'),
                    (b'private-fixture-sentinel', 3, 'UNKNOWN')):
                p.write_bytes(data)
                r = subprocess.run([sys.executable, str(Path(__file__).with_name('execution_trace.py')),
                                    str(p), '--executor-exit', '0'], capture_output=True, text=True, check=False)
                self.assertEqual(r.returncode, status)
                self.assertEqual(json.loads(r.stdout)['decision'], decision)
                self.assertNotIn('private-fixture-sentinel', r.stdout + r.stderr)

    @unittest.skipUnless(os.environ.get('ADF_ADDY_EXECUTION_STATUS'), 'pinned upstream JS not supplied')
    def test_actual_upstream_parity_and_counterexamples(self):
        source = Path(os.environ['ADF_ADDY_EXECUTION_STATUS']).resolve()
        data = source.read_bytes()
        self.assertEqual(hashlib.sha1(f'blob {len(data)}\0'.encode()+data).hexdigest(),
                         '0a4749e8e650642e4fe8975b41967f18fb8bff75')
        program = "const f=require(process.argv[1]).executionFailure; const fs=require('fs'); console.log(JSON.stringify(JSON.parse(fs.readFileSync(0,'utf8')).map(x=>f(x)===null)));"
        names = list(CASES) + list(EXTRA)
        inputs = [CASES[n][0] if n in CASES else EXTRA[n] for n in names]
        p = subprocess.run(['node', '-e', program, str(source)], input=json.dumps([x.decode() for x in inputs]),
                           capture_output=True, text=True, check=True, timeout=10)
        original = dict(zip(names, json.loads(p.stdout)))
        c = dict(source_sha256=sha(data), candidate_sha256=sha(Path(__file__).with_name('execution_trace.py').read_bytes()),
                 grader_sha256=sha(Path(__file__).read_bytes()), environment_sha256=sha(sys.version.encode()+subprocess.check_output(['node','--version'])),
                 cases=[dict(id=n, task_sha256=sha(CASES[n][0]), trials=1, criteria=[dict(id='eligibility',effect='execution-completeness',requirement='matches independently specified eligibility')]) for n in CASES])
        observations = []
        for name, (raw, expected) in CASES.items():
            for arm, value in [('source', original[name]), ('candidate', check(raw, 0) is None)]:
                observations.append(dict(case=name, trial=1, arm=arm, contract_sha256=contract_hash(c),
                    run_id=name+':'+arm, artifact='local:'+sha(raw)+':'+arm,
                    obligations=[dict(gate='eligibility',verdict='PASS' if value==expected else 'FAIL',sources=['actual function execution'])]))
        result = decide(dict(schema='adf/skill-parity@1', contract=c, observations=observations))
        self.assertEqual(result['verdict'], 'PASS', result)
        print('paired preserved:', len(result['comparisons']))
        for name, raw in EXTRA.items():
            self.assertTrue(original[name], name)
            self.assertIsNotNone(check(raw, 0), name)
            print('intentional stricter boundary:', name)


if __name__ == '__main__':
    unittest.main(verbosity=2)
