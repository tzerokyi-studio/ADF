"""Gstack residual composition trials: no new production atom or upstream execution."""
from pathlib import Path
import json
import os
import subprocess
import tempfile
import unittest

from keyed_rows import compare_keyed_rows
from trace_order import evaluate
from docs_governance.command_profiles import argparse_profile, compare
from run_cost import summarize


class DeliveryPaths(unittest.TestCase):
    def test_merge_prefix_tree_not_individual_branch_green(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            env = dict(os.environ, GIT_CONFIG_NOSYSTEM='1', GIT_CONFIG_GLOBAL=os.devnull,
                       GIT_AUTHOR_NAME='Fixture', GIT_AUTHOR_EMAIL='fixture@example.invalid',
                       GIT_COMMITTER_NAME='Fixture', GIT_COMMITTER_EMAIL='fixture@example.invalid')
            def git(*args, check=True):
                return subprocess.run(['git', *args], cwd=root, env=env, check=check,
                                      capture_output=True, text=True, timeout=10)
            def put(name, value):
                (root / name).write_text(value)
                git('add', name)
                git('commit', '-qm', name)
            def tree(ref):
                return git('rev-parse', ref + '^{tree}').stdout.strip()
            git('init', '-q', '-b', 'main')
            put('base', 'base')
            git('switch', '-qc', 'a')
            put('a', 'a')
            git('switch', '-q', 'main')
            git('switch', '-qc', 'b')
            put('b', 'b')
            git('switch', '-qc', 'train', 'main')
            git('merge', '--no-ff', '-qm', 'prefix 1', 'a')
            prefix1 = tree('HEAD')
            git('merge', '--no-ff', '-qm', 'prefix 2', 'b')
            prefix2 = tree('HEAD')
            self.assertNotEqual(tree('b'), prefix2)
            git('switch', '-q', 'main')
            git('merge', '--squash', 'a')
            git('commit', '-qm', 'squash a')
            self.assertEqual(tree('main'), prefix1)
            git('merge', '--squash', 'b')
            git('commit', '-qm', 'squash b')
            self.assertEqual(tree('main'), prefix2)
            put('base', 'drift')
            self.assertNotEqual(tree('main'), prefix2)

    def test_review_readback_and_next_phase_order(self):
        def call(i):
            return {'type':'assistant','message':{'content':[
                {'type':'tool_use','id':i,'name':'Bash','input':{}}]}}
        def returned(i):
            return {'type':'user','message':{'content':[
                {'type':'tool_result','tool_use_id':i,'is_error':False}]}}
        terminal = {'type':'result','subtype':'success','is_error':False}
        edges = {'readback-before-verify':('readback','verify'),
                 'verify-before-next':('verify','next')}
        matches = {'readback':['r'],'verify':['v'],'next':['n']}
        def grade(events, labels=matches):
            trace = ('\n'.join(map(json.dumps, [*events,terminal]))+'\n').encode()
            return [row['verdict'] for row in evaluate(trace,0,edges,labels,'fixture:labels')]
        self.assertEqual(grade([call('r'),returned('r'),call('v'),returned('v'),
                                call('n'),returned('n')]), ['PASS','PASS'])
        self.assertEqual(grade([call('r'),call('v'),returned('r'),returned('v'),
                                call('n'),returned('n')]), ['FAIL','PASS'])
        self.assertEqual(grade([call('r'),returned('r'),call('v'),call('n'),
                                returned('v'),returned('n')]), ['PASS','FAIL'])

    def test_motion_seam_is_not_rest_or_outside_mask_proof(self):
        empty = bytes([0,0,0,0])
        still = bytes([0,9,9,0])
        mask = [False,True,True,False]
        frames = [empty, bytes([0,3,4,0]), still, empty, empty]
        def checks(f):
            return (f[0]==f[4], f[3]==empty, f[2]==still,
                    all(all(x==y for x,y,m in zip(frame,empty,mask) if not m)
                        for frame in f))
        self.assertEqual(checks(frames), (True,True,True,True))
        bad = list(frames); bad[2] = bytes([0,8,9,0])
        self.assertEqual(checks(bad), (True,True,False,True))
        bad = list(frames); bad[3] = bytes([0,1,0,0])
        self.assertEqual(checks(bad), (True,False,True,True))
        bad = list(frames); bad[1] = bytes([1,3,4,0])
        self.assertEqual(checks(bad), (True,True,True,False))
        bad = list(frames); bad[4] = bytes([0,1,0,0])
        self.assertEqual(checks(bad), (False,True,True,True))

    def test_host_projection_requires_command_and_required_output(self):
        source = """import argparse
def main():
    p = argparse.ArgumentParser()
    p.add_argument('--scope')
    p.parse_args()
"""
        profiles = {'host-tool': argparse_profile(source)}
        selected = {'phase1': ('host-tool', ['--scope'])}
        self.assertEqual(compare(selected, profiles)['phase1']['verdict'], 'PASS')
        self.assertEqual(compare({'phase1':('host-tool',['--old-scope'])},
                                 profiles)['phase1']['verdict'], 'FAIL')
        self.assertEqual(compare({'phase1':('other-host',[])},
                                 profiles)['phase1']['verdict'], 'UNKNOWN')
        expected = [('plan','scope'),('review','findings')]
        self.assertEqual(compare_keyed_rows(expected, [('plan','scope')])['missing'], ['review'])
        self.assertEqual(compare_keyed_rows(expected, [('plan','scope'),('review','none')])
                         ['changed'], ['review'])
        self.assertEqual(compare_keyed_rows(expected, expected)['changed'], [])

    def test_failed_benchmark_arm_cannot_be_omitted_for_cost(self):
        result = summarize({'a': (3,'PASS'),'b': (9,'FAIL'),'c': (None,'UNKNOWN')})
        self.assertEqual(result['observed_cost'], 12)
        self.assertEqual(result['attempts'], 3)
        self.assertIsNone(result['cost_per_pass'])
        self.assertEqual(str(result['success_rate_bounds'][0]), '1/3')


if __name__ == '__main__':
    unittest.main()
