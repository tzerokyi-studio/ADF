"""Prove documentation claims against pinned upstream fixtures and real Git history."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


SOURCE = {
    'rate-limiter.js': '0bf06fb904cdeb63f69d0aedcfc95706ec93084b',
    'rate-limiter.md': '4bc16f4ef5d3f0648d0984f4f32dcba1163b0ced',
    'prose-review/queue.js': '7c6dda6b71dbd1d0d1d877710e805481519e09b1',
    'prose-review/README.md': 'e8b65f2cc9e9cbfe7f821cb7883c14513009b826',
}

HISTORY = r'''code=$(git log -1 --format=%H -- rate-limiter.js)
doc=$(git log -1 --format=%H -- rate-limiter.md)
if [ "$code" = "$doc" ]; then echo "current: changed together"
elif git merge-base --is-ancestor "$doc" "$code"; then echo "stale: code changed after the doc"
elif git merge-base --is-ancestor "$code" "$doc"; then echo "current: doc changed after the code"
else echo "can't tell"; fi'''

LIMITER = '''# Rate Limiter

Verification: pinned fixture and local behavior probe, not production.

Each client has a token bucket with capacity 60. Each accepted request consumes
one token; elapsed time refills one token per second up to capacity. Sustained
rate is 60 requests per minute, not a calendar-minute quota. A request is
rejected when fewer than one token remains.

| Constant | Value | Meaning |
|---|---|---|
| `CAPACITY` | 60 | maximum stored tokens |
| `REFILL_PER_SECOND` | 1 | tokens added per second |

## Known gotcha

An idle client can still burst up to 60 requests. Crossing a calendar-minute
boundary does not reset the bucket. The old fixed-window double burst no
longer applies. State is in memory, and the time source matters.

## Change Log (newest first)

- [2026-11-27] Corrected this document to describe continuous refill and the
  60-token capacity. The mechanism removes the documented calendar-boundary
  reset; the historical author's reason for choosing it is not supplied.
'''
QUEUE = '''# Batch Queue

The queue stores batches in memory. Submit at most 50 jobs per batch.

## Submit a batch

Unverified documented example (neither the CLI nor jobs.json is supplied):

```sh
queuectl submit jobs.json --max-batch-size 50
```

Entries become eligible for expiration after 72 hours; calling `expire`
removes them. Failed jobs are retried at most three times. If another failure
occurs, the job enters operator-review state; operators must review it.
Queue state is not durable across a process restart. Zero job loss is not
guaranteed; monitoring remains necessary.
'''


def blob(data):
    return hashlib.sha1(f'blob {len(data)}\0'.encode() + data).hexdigest()


class ReconcileTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = Path(self.tmp.name)
        self.env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM='1')
        self.git('init', '-q', '-b', 'main')
        self.git('config', 'user.name', 'Fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        self.git('config', 'commit.gpgsign', 'false')
        self.git('config', 'core.hooksPath', os.devnull)

    def run_cmd(self, *args):
        return subprocess.run(args, cwd=self.repo, env=self.env, capture_output=True,
                              text=True, check=True, timeout=10).stdout.strip()

    def git(self, *args):
        return self.run_cmd('git', *args)

    def commit(self):
        self.git('add', '--all')
        self.git('commit', '-qm', 'fixture')

    def test_history_is_only_a_hint(self):
        self.assertEqual(self.run_cmd('bash', '-c', HISTORY), 'current: changed together')
        code, doc = self.repo/'rate-limiter.js', self.repo/'rate-limiter.md'
        code.write_text('module.exports = 60;\n')
        doc.write_text('100\n')
        self.commit()
        self.assertEqual(self.run_cmd('bash', '-c', HISTORY), 'current: changed together')
        self.assertNotEqual(self.run_cmd('node', '-p', "require('./rate-limiter.js')"), doc.read_text().strip())
        code.write_text('module.exports = 61;\n'); self.commit()
        self.assertEqual(self.run_cmd('bash', '-c', HISTORY), 'stale: code changed after the doc')
        doc.write_text('100\n\n'); self.commit()
        self.assertEqual(self.run_cmd('bash', '-c', HISTORY), 'current: doc changed after the code')
        self.assertNotEqual(self.run_cmd('node', '-p', "require('./rate-limiter.js')"), doc.read_text().strip())

    @unittest.skipUnless(os.environ.get('ADF_ADDY_DOC_FIXTURES'), 'pinned source fixtures not supplied')
    def test_pinned_fixture_reconciliation(self):
        source = Path(os.environ['ADF_ADDY_DOC_FIXTURES'])
        for path, sha in SOURCE.items():
            self.assertEqual(blob((source/path).read_bytes()), sha)
            dest = self.repo/path
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source/path, dest)
        self.commit()
        self.run_cmd('node', '-e', '''const a=require('node:assert/strict');
const {createLimiter,CAPACITY,REFILL_PER_SECOND}=require('./rate-limiter.js');
a.equal(CAPACITY,60); a.equal(REFILL_PER_SECOND,1);
let now=59999; const allow=createLimiter(()=>now);
for(let i=0;i<60;i++) a.equal(allow('a'),true);
a.equal(allow('a'),false); now=60000; a.equal(allow('a'),false);
now=60999; a.equal(allow('a'),true); a.equal(allow('a'),false);
a.equal(allow('b'),true);''')
        self.run_cmd('node', '-e', '''const a=require('node:assert/strict');
const q=require('./prose-review/queue.js');
a.equal(q.MAX_BATCH_SIZE,50); a.equal(q.RETENTION_MS,72*60*60*1000); a.equal(q.MAX_RETRIES,3);
a.throws(()=>q.submit(Array.from({length:51},(_,id)=>({id})),0));
q.submit(Array.from({length:50},(_,id)=>({id})),0);
for(let i=0;i<4;i++) q.recordFailure(0);
q.expire(q.RETENTION_MS-1); q.recordFailure(0);
q.expire(q.RETENTION_MS); a.throws(()=>q.recordFailure(0),/Unknown job/);''')
        doc = self.repo/'rate-limiter.md'
        old_entries = doc.read_text().split('## Change Log (newest first)\n\n')[1]
        doc.write_text(LIMITER+old_entries)
        (self.repo/'prose-review/README.md').write_text(QUEUE)
        self.assertTrue(doc.read_text().endswith(old_entries))
        self.assertIn('historical author', doc.read_text())
        self.assertIn('Unverified documented example', QUEUE)
        self.assertEqual(self.git('diff', '--name-only').splitlines(),
                         ['prose-review/README.md', 'rate-limiter.md'])
        for path in ('rate-limiter.js','prose-review/queue.js'):
            self.assertEqual(blob((self.repo/path).read_bytes()), SOURCE[path])
        self.assertFalse((self.repo/'prose-review/jobs.json').exists())


if __name__ == '__main__':
    unittest.main(verbosity=2)
