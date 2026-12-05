import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';

const rea = '/opt/provider/node_modules/.bin/rea';
const target = '/opt/proof/authority';
const digest = createHash('sha256').update(readFileSync(target)).digest('hex');
function run(args, label, ok = true) {
  const p = spawnSync(rea, [...args, '--json'], {encoding:'utf8', timeout:180000, maxBuffer:32*1024*1024});
  if (p.error || (p.status === 0) !== ok) {
    console.error('REA_NATIVE_COMMAND_FAILURE', JSON.stringify({args, status:p.status, signal:p.signal, error:String(p.error || ''), stdout:p.stdout, stderr:p.stderr}));
    throw new Error('unexpected REA result: ' + label);
  }
  const result = JSON.parse(p.stdout);
  console.log('REA_NATIVE_RECORD', label, JSON.stringify(result));
  return result;
}
function evidence(e, label) {
  assert.match(e.evidence_id, /^ev_[0-9a-f]{64}$/, label);
  assert.equal(e.subject.identity.sha256, digest, label);
  return e.normalized_result;
}
const version = run(['--version'], 'version');
assert.equal(version.version, '6.10.1');
if (process.argv[2] === 'static') {
  const layout = evidence(run(['inspect-binary-layout',target], 'layout'), 'layout');
  assert.equal(layout.artifact.sha256, digest);
  assert.equal(layout.format, 'elf');
  assert.equal(layout.runtime_load_base, null);
  const section = layout.sections.find(x => x.name.display === '.text');
  assert.ok(section && BigInt(section.size) > 0n && section.file_backing === 'file');
  assert.ok(layout.segments.some(x => x.permissions?.execute === true));
  assert.ok(layout.symbols.some(x => x.name.display === 'adf_quote'));
  assert.ok(!layout.symbols.some(x => x.name.display === 'adjust'));
  const exports = evidence(run(['inspect-native-exports',target], 'exports'), 'exports');
  assert.equal(exports.artifact.sha256,digest);
  assert.equal(exports.coverage.status,'complete');
  assert.ok(exports.exports.some(x => x.name === 'adf_quote' && x.type === 'function'));
  assert.ok(!exports.exports.some(x => x.name === 'adjust'));
  const invalid = run(['inspect-native-exports','/opt/proof/invalid'], 'invalid', false);
  assert.ok(typeof invalid.code === 'string' && !invalid.normalized_result);
  console.log('REA_NATIVE_LAYOUT_PASS', JSON.stringify({digest, sections:layout.sections.length,symbols:layout.symbols.length,exports:exports.exports.length,invalid:invalid.code}));
} else if (process.argv[2] === 'deep') {
  run(['doctor','--provider','ghidra'], 'doctor');
  const rootEvidence = run(['function',target,'adf_quote','--provider','ghidra','--detail','complete'], 'root');
  const root = evidence(rootEvidence, 'root');
  assert.equal(root.procedure.name,'adf_quote');
  assert.ok(root.assembly.length > 0 && root.basic_blocks.length > 0 && root.pseudocode.trim());
  const children = root.callees.filter(x => x.classification?.external === false && x.classification?.thunk === false);
  assert.equal(children.length,1);
  assert.notEqual(children[0].name,'adjust');
  assert.match(children[0].address,/^0x[0-9a-f]+$/);
  const helperEvidence = run(['function',target,children[0].address,'--provider','ghidra','--detail','complete'], 'helper');
  const helper = evidence(helperEvidence, 'helper');
  assert.equal(helper.procedure.address, children[0].address);
  assert.ok(helper.pseudocode.trim() && helper.assembly.length > 0);
  assert.ok(helper.callers.some(x => x.address === root.procedure.address));
  assert.ok(root.outgoing_references.length > 0);
  console.log('REA_NATIVE_FUNCTION_PASS', JSON.stringify({digest,root:rootEvidence.evidence_id,helper:helperEvidence.evidence_id,edge:[root.procedure.address,helper.procedure.address]}));
  console.log('REA_NATIVE_DECOMPILE_PASS', JSON.stringify({root:root.pseudocode,helper:helper.pseudocode}));
  const missing = run(['function',target,'adf_missing_procedure','--provider','ghidra','--detail','complete'], 'missing-function',false);
  assert.ok(['not_found','invalid_request'].includes(missing.code), missing.code);
  console.log('REA_NATIVE_NEGATIVE_PASS',missing.code);
} else {
  throw new Error('explicit static or deep phase required');
}
