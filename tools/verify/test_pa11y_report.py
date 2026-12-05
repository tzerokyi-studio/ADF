import copy
import hashlib
import shutil
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from report_gate import assess
from skill_parity import contract_hash, decide

URL = 'https://example.test/'
TOOL = Path(__file__).with_name('report_gate.py')


def row(code):
    return {'typeCode': code, 'type': {1:'error', 2:'warning', 3:'notice'}[code],
            'message':'private-fixture-sentinel'}

# MIT notice: licenses/addy-agent-skills-MIT.txt. No npx or live browser.
SOURCE = r"""
if [ ! -s "$1" ]; then printf failed; exit; fi
if [ "$2" -ne 0 ] && [ "$2" -ne 2 ]; then printf failed; exit; fi
if node -e 'const fs = require("fs"); const report = JSON.parse(fs.readFileSync(process.argv[1], "utf8")); if (!Array.isArray(report)) process.exit(1);' "$1" >/dev/null 2>&1; then
  node -e 'const fs = require("fs"); const issues = JSON.parse(fs.readFileSync(process.argv[1], "utf8")); const levels = issues.map(issue => (issue.typeCode === 1 ? "serious" : issue.typeCode === 2 ? "moderate" : "minor")); console.log(JSON.stringify(levels));' "$1"
else printf invalid-report; fi
"""


def sha(data):
    return hashlib.sha256(data).hexdigest()


class Pa11yTests(unittest.TestCase):
    def cli(self, tool, report, status, *, observed=URL, targets=None):
        with tempfile.TemporaryDirectory() as d:
            r, t = Path(d)/'report.json', Path(d)/'targets.json'
            r.write_text(json.dumps(report))
            t.write_text(json.dumps([URL] if targets is None else targets))
            args = [sys.executable, str(TOOL), tool, str(r), '--targets', str(t), '--scanner-exit', str(status)]
            if observed is not None:
                args += ['--observed-target', observed]
            p = subprocess.run(args, capture_output=True, text=True, timeout=10)
            self.assertEqual(p.stderr, '')
            self.assertNotIn('private-fixture-sentinel', p.stdout+p.stderr)
            return p.returncode, json.loads(p.stdout)

    def test_counts_and_status(self):
        for rows, status, expected, blocking in [([],0,'PASS',0), ([row(2),row(3)],0,'PASS',0),
                ([row(1),row(2),row(3)],2,'FAIL',1), ([row(1)],0,'FAIL',1)]:
            before = copy.deepcopy(rows)
            r = assess('pa11y', rows, [URL], status, observed_target=URL)
            self.assertEqual((r['verdict'],r['finding_count'],r['blocking_count']), (expected,len(rows),blocking))
            self.assertEqual(rows,before)

    def test_unknown_boundaries(self):
        for report, status, observed, targets in [([],1,URL,[URL]), ([],2,URL,[URL]), ([],0,None,[URL]),
                ([],0,URL,['https://wrong.test/']), ([],0,URL,[URL,'https://wrong.test/']),
                ([],0,'not a URL',[URL]), ({},0,URL,[URL]), ([{}],0,URL,[URL]),
                ([{'typeCode':True}],0,URL,[URL]), ([{'typeCode':4}],0,URL,[URL]),
                ([{'typeCode':1,'type':'notice'}],2,URL,[URL])]:
            with self.subTest(report=report,status=status,observed=observed):
                code,result = self.cli('pa11y',report,status,observed=observed,targets=targets)
                self.assertEqual((code,result['verdict']),(3,'UNKNOWN'))

    def test_dual_report_composition(self):
        for axe_rows, ax, pa_rows, pa, expected in [([],0,[],0,('PASS','PASS')),
                ([],0,[row(1)],2,('PASS','FAIL')), ([{'impact':'serious'}],0,[],0,('FAIL','PASS')),
                ([],1,[],0,('UNKNOWN','PASS')), ([],0,[],1,('PASS','UNKNOWN'))]:
            a = self.cli('axe',[{'url':URL,'violations':axe_rows}],ax,observed=None)
            b = self.cli('pa11y',pa_rows,pa)
            self.assertEqual((a[1]['verdict'],b[1]['verdict']),expected)
            self.assertEqual((a[0],b[0]),tuple({'PASS':0,'FAIL':2,'UNKNOWN':3}[v] for v in expected))
            self.assertNotIn('accessibility_pass',a[1]); self.assertNotIn('accessibility_pass',b[1])

    def test_existing_scanner_does_not_accept_external_target(self):
        self.assertEqual(self.cli('axe',[{'url':URL,'violations':[]}],0)[0],3)

    @unittest.skipUnless(shutil.which('node') and shutil.which('bash'), 'source slice needs Node and Bash')
    def test_source_slice_parity_and_stricter_cases(self):
        cases = [([],0,('PASS',0,0)), ([row(2),row(3)],0,('PASS',2,0)),
                 ([row(1),row(2),row(3)],2,('FAIL',3,1)), ([row(1)],0,('FAIL',1,1)),
                 ([],1,('UNKNOWN',None,None)), ({},0,('UNKNOWN',None,None))]
        c = dict(source_sha256=sha(SOURCE.encode()), candidate_sha256=sha(TOOL.read_bytes()),
                 grader_sha256=sha(Path(__file__).read_bytes()), environment_sha256=sha(sys.version.encode()+subprocess.check_output(['node','--version'])),
                 cases=[dict(id=str(i),task_sha256=sha(json.dumps([report,status,expected]).encode()),trials=1,
                             criteria=[dict(id='result',effect='report-eligibility-and-severity',requirement='expected verdict and counts')])
                        for i,(report,status,expected) in enumerate(cases)])
        observations=[]
        with tempfile.TemporaryDirectory() as d:
            path=Path(d)/'report.json'
            def original(report,status):
                path.write_text(json.dumps(report))
                p=subprocess.run(['bash','-c',SOURCE,'source',str(path),str(status)],capture_output=True,text=True,check=True,timeout=10)
                if p.stdout in ('failed','invalid-report'):
                    return ('UNKNOWN',None,None)
                levels=json.loads(p.stdout); blocking=levels.count('serious')
                return ('FAIL' if blocking else 'PASS',len(levels),blocking)
            for i,(report,status,expected) in enumerate(cases):
                _,r=self.cli('pa11y',report,status)
                candidate=(r['verdict'],r.get('finding_count'),r.get('blocking_count'))
                for arm,value in [('source',original(report,status)),('candidate',candidate)]:
                    observations.append(dict(case=str(i),trial=1,arm=arm,contract_sha256=contract_hash(c),run_id=f'{i}:{arm}',artifact=f'fixture:{i}:{arm}',obligations=[dict(gate='result',verdict='PASS' if value==expected else 'FAIL',sources=['actual subprocess observation'])]))
            result=decide(dict(schema='adf/skill-parity@1',contract=c,observations=observations))
            self.assertEqual(result['verdict'],'PASS',result)
            print('paired source-slice cells:',len(result['comparisons']))
            for report,status in [([{'typeCode':4}],0),([],2)]:
                self.assertEqual(original(report,status)[0],'PASS')
                self.assertEqual(self.cli('pa11y',report,status)[1]['verdict'],'UNKNOWN')


if __name__ == '__main__':
    unittest.main(verbosity=2)
