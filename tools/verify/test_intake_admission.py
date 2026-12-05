import copy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from evidence_json import contract_hash
from intake_admission import decide, ROOT
from source_intake import lookup


class IntakeAdmissionTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        (self.root / 'nodes').mkdir()
        (self.root / 'nodes/owner.md').write_text('# owner')
        (self.root / 'nodes/verifier.md').write_text('# verifier')
        (self.root / 'MISSION.md').write_text('# Scope')
        (self.root / 'ADF.md').write_text('[mission](MISSION.md#scope)')
        (self.root / 'capabilities.json').write_text(json.dumps(dict(
            schema='adf/capabilities@1', kernel_entries=['MISSION.md#scope'], entries=[
                dict(id='analyze.owner', roles=['Analyze'], effect='test',
                     entry=dict(label='owner', target='nodes/owner.md')),
                dict(id='verify.owner', roles=['Verify'], effect='test',
                     entry=dict(label='owner', target='nodes/verifier.md'))])))
        (self.root / 'CAPABILITIES.md').write_text('stale view')
        self.item = dict(slice='skill.md', names=['example'], revision='a'*40,
                         scope='test', receipt='receipt.md',
                         recorded_at='2026-11-29T00:00:00Z', evidence_revision='b'*40)
        self.row = dict(id='github.com/example/project', aliases=[], revision='a'*40,
                        state='PARTIAL', covered=[], receipt='receipt.md', distilled=[self.item])
        self.data = dict(sources=[self.row])
        self.base = dict(sources=[])
        self.admission = dict(kind='reasoning', disposition='reuse', effects=['R1'],
                              owners=['analyze.owner'], proof=dict(kind='skill-parity', path='proof.json'),
                              retained_dependencies=[])

    def verdict(self):
        return decide(self.data, self.base, self.root)['verdict']

    def write(self, record):
        (self.root / 'proof.json').write_text(json.dumps(record))

    def paired(self):
        c = {k:'a'*64 for k in ('source_sha256','candidate_sha256','environment_sha256','grader_sha256')}
        c['required_effects'] = ['R1']
        c['cases'] = [dict(id='case',task_sha256='b'*64,trials=1,
                           criteria=[dict(id='g',effect='R1',requirement='same observed result')])]
        return dict(schema='adf/skill-parity@1', contract=c, observations=[
            dict(case='case',trial=1,arm=arm,contract_sha256=contract_hash(c),
                 run_id=arm,artifact=arm+'.json',
                 obligations=[dict(gate='g',verdict='PASS',sources=['synthetic'])])
            for arm in ('source','candidate')])

    def test_provider_separation_and_legacy(self):
        self.assertEqual(self.verdict(),'UNKNOWN')
        self.base = copy.deepcopy(self.data)
        self.assertEqual(self.verdict(),'PASS')
        self.base = dict(sources=[])
        self.row['provider_proofs'] = self.row.pop('distilled')
        self.assertEqual(self.verdict(),'PASS')
        self.assertNotIn('distilled',lookup(self.data,'example'))
        self.base = copy.deepcopy(self.data)
        self.row['distilled'] = self.row.pop('provider_proofs')
        self.assertEqual(self.verdict(),'FAIL')

    def test_frozen_absorption_history_cannot_disappear_or_change(self):
        self.base = copy.deepcopy(self.data)
        self.assertEqual(self.verdict(),'PASS')
        self.item['receipt'] = 'rewritten.md'
        self.assertEqual(self.verdict(),'FAIL')
        self.item['receipt'] = 'receipt.md'
        self.row['provider_proofs'] = self.row.pop('distilled')
        self.assertEqual(self.verdict(),'FAIL')
        self.row['distilled'] = self.row.pop('provider_proofs')
        self.data['sources'] = []
        self.assertEqual(self.verdict(),'FAIL')

    def test_one_catalog_snapshot_for_multiple_owners_and_verifier(self):
        from capability_lookup import read_catalog_snapshot
        self.item['admission'] = self.admission
        self.admission.update(kind='executable', owners=['analyze.owner','MISSION.md#scope'],
                              proof=dict(kind='owner-verdict',path='proof.json'))
        self.write(dict(revision=self.item['evidence_revision'],scope=self.item['scope'],
            verifier='verify.owner',obligations=[dict(gate='R1',verdict='PASS',
                source='source',candidate='candidate',comparison='comparison')]))
        with patch('intake_admission.read_catalog_snapshot', wraps=read_catalog_snapshot) as read:
            self.assertEqual(self.verdict(),'PASS')
            read.assert_called_once_with(self.root)

    def test_canonical_entry_and_parity(self):
        self.item['admission'] = self.admission
        proof = self.paired()
        self.write(proof)
        self.assertEqual(self.verdict(),'PASS')
        self.admission['owners'] = ['MISSION.md#scope']
        self.assertEqual(self.verdict(),'PASS')
        (self.root / 'ADF.md').write_text('[fake](nodes/owner.md)')
        self.assertEqual(self.verdict(),'PASS')
        for owner in ('nodes/owner.md','analyze.external','invented'):
            self.admission['owners'] = [owner]
            self.assertEqual(self.verdict(),'UNKNOWN')
        self.admission['owners'] = ['analyze.owner']
        self.admission['effects'] = ['R1','R2']
        self.assertEqual(self.verdict(),'UNKNOWN')
        self.admission['effects'] = ['R1']
        proof['observations'][1]['obligations'][0]['verdict']='FAIL'
        self.write(proof)
        self.assertEqual(self.verdict(),'FAIL')
        proof['observations'].pop()
        self.write(proof)
        self.assertEqual(self.verdict(),'UNKNOWN')

    def test_existing_owner_proof_not_agent_trial(self):
        self.item['admission'] = self.admission
        self.admission['proof']['kind'] = 'owner-verdict'
        proof = dict(revision=self.item['evidence_revision'],scope=self.item['scope'],
                     verifier='verify.owner',obligations=[
                         dict(gate='R1',verdict='PASS',source='source-observation',
                              candidate='candidate-observation',comparison='owner-verifier-result')])
        self.write(proof)
        self.assertEqual(self.verdict(),'UNKNOWN')
        self.admission['kind'] = 'executable'
        self.assertEqual(self.verdict(),'PASS')
        proof['verifier']='analyze.owner'
        self.write(proof)
        self.assertEqual(self.verdict(),'UNKNOWN')
        proof['verifier']='verify.owner'
        proof['obligations'][0]['candidate']='source-observation'
        self.write(proof)
        self.assertEqual(self.verdict(),'UNKNOWN')
        proof['obligations'][0]['candidate']='candidate-observation'
        proof['obligations'][0]['verdict']='FAIL'
        self.write(proof)
        self.assertEqual(self.verdict(),'FAIL')
        proof['revision']='c'*40
        self.write(proof)
        self.assertEqual(self.verdict(),'UNKNOWN')

    def test_current_index_provider_proofs_retained(self):
        from evidence_json import load
        index=load(ROOT/'experiments/source-intake.json')
        self.assertEqual(decide(index,index,ROOT)['verdict'],'PASS')
