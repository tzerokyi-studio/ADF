import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import { Script } from 'node:vm';
import { gzipSync } from 'node:zlib';

const rea = process.env.REA_CLI || '/opt/provider/node_modules/.bin/rea';
const allSlices = ["S5-sqlite","S5-pyc","S5-maven","S5-nuget","S5-beam","S5-v8","S5-kconfig","S5-dtb","S5-elf-notes","S5-go","S5-pe-imports","S5-entropy"];
const requested = process.env.ADF_REA_PHASE5_SLICES;
const selected = requested === undefined || requested === '' ? allSlices : requested.split(',');
assert.ok(selected.length && new Set(selected).size === selected.length && selected.every(id => allSlices.includes(id)), 'Unknown or duplicate phase 5 slice');
const expected = [...selected.flatMap(id => ['positive','negative','integrity'].map(s => id+'.'+s)), 'S5-batch.cleanup'];
const root = mkdtempSync('/tmp/adf-rea-phase5-');
const sha = path => createHash('sha256').update(readFileSync(path)).digest('hex');
const verdicts = [];
function invoke(args, success = true) {
  const result = spawnSync(rea, [...args, '--json'], {
    encoding: 'utf8', timeout: 90000, maxBuffer: 16 * 1024 * 1024,
    env: { ...process.env, REA_LOG_LEVEL: 'silent' },
  });
  if (result.error) throw result.error;
  assert.equal(result.signal, null, JSON.stringify(args));
  assert.equal(result.status, success ? 0 : 1, JSON.stringify({args, stdout: result.stdout, stderr: result.stderr}));
  return JSON.parse(result.stdout);
}
function evidence(command, path, args = []) {
  const digest = sha(path);
  const result = invoke([command, path, ...args]);
  assert.match(result.evidence_id, /^ev_[0-9a-f]{64}$/);
  assert.equal(result.confidence, 'observed');
  assert.equal(result.normalized_result.artifact.sha256, digest);
  assert.equal(sha(path), digest);
  console.log('REA_PHASE5_EVIDENCE', JSON.stringify({command, result}));
  return result.normalized_result;
}
function refusal(command, path, args = [], code = 'invalid_request') {
  const digest = sha(path);
  const result = invoke([command, path, ...args], false);
  assert.equal(result.code, code);
  assert.equal(result.details.operation, command.replaceAll('-', '_'));
  assert.equal(sha(path), digest);
  console.log('REA_PHASE5_REFUSAL', JSON.stringify({command, result}));
  return result;
}
function python(script, ...args) {
  const result = spawnSync('python3', ['-I', '-c', script, ...args], {
    encoding: 'utf8', timeout: 30000, maxBuffer: 1024 * 1024,
  });
  if (result.error) throw result.error;
  assert.equal(result.status, 0, result.stderr);
  return result.stdout;
}
function check(id, fn) {
  try {
    fn();
    verdicts.push({id, verdict: 'PASS'});
  } catch (error) {
    verdicts.push({id, verdict: 'FAIL', error: String(error), stack: error.stack});
  }
}
function slice(id, fn) {
  if (!selected.includes(id)) return;
  const dir = join(root, id);
  mkdirSync(dir);
  try { fn(dir); } catch (error) {
    verdicts.push({id: id + '.fixture', verdict: 'UNKNOWN', error: String(error), stack: error.stack});
  }
}
try {
  const version = invoke(['--version']);
  assert.equal(version.version, '6.10.1');
  slice('S5-sqlite', dir => {
    const path = join(dir, 'owned.db');
    const db = new DatabaseSync(path);
    try {
      db.exec("CREATE TABLE settings(id INTEGER, value BLOB); INSERT INTO settings VALUES(1,X'01'),(9007199254740993,X'00FF'),(3,X'03');");
    } finally { db.close(); }
    const before = sha(path);
    check('S5-sqlite.positive', () => {
      const inventory = evidence('inspect-sqlite-database', path);
      assert.equal(inventory.schema.scope, 'inventory');
      assert.ok(inventory.schema.tables.some(x => x.name === 'settings' && x.kind === 'table'));
      const selected = evidence('inspect-sqlite-database', path, [
        '--table','settings','--column','id','--column','value','--row-offset','1','--row-limit','1',
      ]);
      assert.deepEqual(selected.rows.columns, ['id','value']);
      assert.equal(selected.rows.order, 'rowid');
      assert.equal(selected.rows.next_row_offset, 2);
      assert.deepEqual(selected.rows.values, [[{type:'integer',value:'9007199254740993'},{type:'blob',hex:'00ff'}]]);
    });
    check('S5-sqlite.negative', () => refusal('inspect-sqlite-database', path, ['--row-offset','1']));
    check('S5-sqlite.integrity', () => assert.equal(sha(path), before));
  });
  slice('S5-pyc', dir => {
    const path = join(dir,'owned.pyc'), broken = join(dir,'broken.pyc');
    const source = join(dir,'owned.py');
    writeFileSync(source, 'def add(n):\n    return n + 731\n');
    const magic = Number(python('import importlib.util,py_compile,sys; py_compile.compile(sys.argv[1],cfile=sys.argv[2],doraise=True,invalidation_mode=py_compile.PycInvalidationMode.CHECKED_HASH); print(int.from_bytes(importlib.util.MAGIC_NUMBER[:2],"little"))', source, path).trim());
    rmSync(source);
    writeFileSync(broken, readFileSync(path).subarray(0, 8));
    const before = sha(path);
    check('S5-pyc.positive', () => {
      const report = evidence('inspect-python-pyc', path);
      assert.equal(report.header.magic, magic);
      assert.equal(report.header.hash_based, true);
      assert.equal(report.header.check_source, true);
      assert.equal(report.coverage.status, 'complete');
      const child = report.code_objects.findIndex(x => x.name === 'add');
      assert.ok(child > 0);
      assert.ok(report.code_objects[0].nested_code.includes(child));
      assert.ok(report.code_objects[child].consts.some(x => x.kind === 'int' && x.value === '731'));
      assert.equal(report.code_objects[child].argcount, 1);
    });
    check('S5-pyc.negative', () => refusal('inspect-python-pyc', broken));
    check('S5-pyc.integrity', () => assert.equal(sha(path), before));
  });
  slice('S5-maven', dir => {
    const path = join(dir,'pom.xml');
    const badDir = join(dir,'bad');
    mkdirSync(badDir);
    const broken = join(badDir,'pom.xml');
    writeFileSync(path, '<project><modelVersion>4.0.0</modelVersion><groupId>org.adf</groupId><artifactId>owned</artifactId><version>1.2.3</version><dependencies><dependency><groupId>org.adf</groupId><artifactId>dep</artifactId><version>4.5.6</version></dependency></dependencies></project>');
    writeFileSync(broken, '<project><artifactId>owned</project>');
    const before = sha(path);
    check('S5-maven.positive', () => {
      const report = evidence('inspect-maven-gradle-metadata', path);
      assert.equal(report.format, 'maven-pom');
      assert.equal(report.coordinates.group_id, 'org.adf');
      assert.equal(report.coordinates.artifact_id, 'owned');
      assert.equal(report.coordinates.version, '1.2.3');
      assert.equal(report.dependencies.length, 1);
      assert.equal(report.dependencies[0].artifact_id, 'dep');
      assert.equal(report.dependencies[0].version, '4.5.6');
    });
    check('S5-maven.negative', () => {
      const result = refusal('inspect-maven-gradle-metadata', broken);
      assert.equal(result.details.partial_observation.sha256, sha(broken));
    });
    check('S5-maven.integrity', () => assert.equal(sha(path), before));
  });
  slice('S5-nuget', dir => {
    const path = join(dir,'Owned.nupkg'), broken = join(dir,'broken.nupkg');
    python('import sys,zipfile; z=zipfile.ZipFile(sys.argv[1],"w"); z.writestr("Owned.nuspec","<package><metadata><id>Owned</id><version>1.2.3</version><authors>ADF</authors><description>Owned fixture</description><dependencies><group targetFramework=\\"net8.0\\"><dependency id=\\"Other\\" version=\\"4.0.0\\"/></group></dependencies></metadata></package>"); z.writestr("lib/net8.0/Owned.dll",b"metadata-only fixture, not an assembly"); z.close()', path);
    writeFileSync(broken, 'not a package');
    const before = sha(path);
    check('S5-nuget.positive', () => {
      const report = evidence('inspect-nuget-nupkg', path);
      assert.equal(report.identity.id, 'Owned');
      assert.equal(report.identity.version, '1.2.3');
      assert.equal(report.identity.authors, 'ADF');
      assert.ok(report.dependency_groups.some(g => g.target_framework === 'net8.0' && g.dependencies.some(d => d.id === 'Other')));
      assert.ok(report.contents.some(x => x.role === 'lib' && x.name === 'lib/net8.0/Owned.dll'));
      assert.equal(report.coverage.status, 'complete');
    });
    check('S5-nuget.negative', () => {
      const result = refusal('inspect-nuget-nupkg', broken);
      assert.ok(result.details.issues.some(x => x.reason === 'invalid_format'));
    });
    check('S5-nuget.integrity', () => assert.equal(sha(path), before));
  });

  const be = (...words) => { const b = Buffer.alloc(4 * words.length); words.forEach((v,i) => b.writeUInt32BE(v,i*4)); return b; };
  const pad = b => Buffer.concat([b, Buffer.alloc((4-b.length%4)%4)]);
  const hash = b => createHash('sha256').update(b).digest('hex');
  slice('S5-beam', dir => {
    const path = join(dir,'owned.beam');
    const chunk = (name,b) => Buffer.concat([Buffer.from(name),be(b.length),pad(b)]);
    const atoms = ['owned','run','module_info','erlang','get_module_info'];
    const atomBytes = Buffer.concat([be(atoms.length),...atoms.map(n=>Buffer.concat([Buffer.from([Buffer.byteLength(n)]),Buffer.from(n)]))]);
    const form = Buffer.concat([Buffer.from('BEAM'),chunk('AtU8',atomBytes),chunk('Code',Buffer.concat([be(16,0,169,4,2),Buffer.from('code')])),chunk('ExpT',be(2,2,0,2,3,1,3)),chunk('ImpT',be(1,4,5,1)),chunk('FunT',be(1,2,1,4,0,0,42))]);
    writeFileSync(path,Buffer.concat([Buffer.from('FOR1'),be(form.length),form]));
    const before=sha(path);
    check('S5-beam.positive',()=>{
      const r=evidence('inspect-erlang-beam',path);
      assert.equal(r.module,'owned'); assert.equal(r.atom_encoding,'utf8');
      assert.deepEqual(r.atoms.map(x=>x.name),atoms);
      assert.deepEqual(r.exports,[{function_index:2,function:'run',arity:0,label:2},{function_index:3,function:'module_info',arity:1,label:3}]);
      assert.deepEqual(r.imports,[{module_index:4,module:'erlang',function_index:5,function:'get_module_info',arity:1}]);
      assert.equal(r.lambdas[0].old_unique,42); assert.equal(r.lambdas[0].function,'run');
      assert.equal(r.code.instructions.bytes,4);
      assert.equal(r.code.functions,2);
      assert.deepEqual(r.chunks.map(x=>x.name),['AtU8','Code','ExpT','ImpT','FunT']);
      assert.equal(r.chunks[0].payload.sha256,hash(atomBytes));
      assert.equal(r.coverage.status,'complete');
    });
    check('S5-beam.negative',()=>refusal('inspect-erlang-beam',path,['--max-atoms','1'],'resource_constraint'));
    check('S5-beam.integrity',()=>assert.equal(sha(path),before));
  });
  slice('S5-v8', dir => {
    const path=join(dir,'owned.jsc'), narrowPath=join(dir,'narrow.jsc'), bad=join(dir,'foreign.jsc');
    const marker='ADF_OWNED_CONFIG_731';
    const source='var settings = {key:"'+marker+'"}; settings.key;';
    const wide=new Script(source,{produceCachedData:true}).createCachedData();
    const narrow=Buffer.concat([wide.subarray(0,28),wide.subarray(32)]);
    const foreign=Buffer.from(wide); foreign.writeUInt32LE(0xdeadbeef,0);
    writeFileSync(path,wide); writeFileSync(narrowPath,narrow); writeFileSync(bad,foreign);
    const before=[sha(path),sha(narrowPath)];
    check('S5-v8.positive',()=>{
      for(const [p,bytes,header] of [[path,wide,32],[narrowPath,narrow,28]]){
        const r=evidence('inspect-v8-code-cache',p,['--min-string-bytes','8']);
        assert.equal(r.header.magic,bytes.readUInt32LE(0)); assert.equal(r.header.magic_build_stable,0xc0de);
        assert.equal(r.header.header_bytes,header); assert.equal(r.header.fields.length,header/4);
        assert.equal(r.header.source_length,source.length);
        assert.equal(r.payload.offset,header); assert.equal(r.payload.bytes,bytes.length-header);
        assert.equal(r.payload.sha256,hash(wide.subarray(32)));
        const obs=r.embedded_strings.find(x=>x.text.includes(marker));
        assert.ok(obs); assert.ok(obs.offset>=header); assert.ok(obs.offset+obs.bytes<=bytes.length);
        assert.equal(r.coverage.scanned_bytes,r.payload.bytes);
      }
    });
    check('S5-v8.negative',()=>{
      const r=refusal('inspect-v8-code-cache',bad,[],'unsupported_target');
      assert.equal(r.details.partial_observation.sha256,sha(bad));
    });
    check('S5-v8.integrity',()=>assert.deepEqual([sha(path),sha(narrowPath)],before));
  });
  slice('S5-kconfig', dir => {
    const path=join(dir,'owned-image'),bad=join(dir,'malformed-image');
    const prefix=Buffer.concat([Buffer.alloc(64),Buffer.from('Linux version 6.6.0 (adf@host) (gcc 12.2.0) #1 SMP\0')]);
    const config=Buffer.from('CONFIG_ADF_TEST=y\nCONFIG_ADF_COUNT=731\n# CONFIG_ADF_OFF is not set\n');
    const frame=b=>Buffer.concat([prefix,Buffer.from('IKCFG_ST'),gzipSync(b),Buffer.from('IKCFG_ED')]);
    writeFileSync(path,frame(config)); writeFileSync(bad,frame(Buffer.from('not Kconfig\n')));
    const before=[sha(path),sha(bad)];
    check('S5-kconfig.positive',()=>{
      const r=evidence('inspect-kernel-build-config',path,['--name','CONFIG_ADF_COUNT']);
      assert.equal(r.banner.version,'6.6.0'); assert.equal(r.banner.compiler,'gcc 12.2.0');
      assert.equal(r.config.status,'present'); assert.equal(r.config.sha256,hash(config));
      assert.equal(r.config.option_count,3); assert.equal(r.config.matched_count,1);
      assert.deepEqual(r.config.entries,[{name:'CONFIG_ADF_COUNT',kind:'number',value:'731',trust:'target-derived-untrusted'}]);
    });
    check('S5-kconfig.negative',()=>{
      const r=evidence('inspect-kernel-build-config',bad);
      assert.equal(r.config.status,'malformed'); assert.equal(r.config.reason,'config_text_invalid');
      assert.deepEqual(r.config.entries,[]);
    });
    check('S5-kconfig.integrity',()=>assert.deepEqual([sha(path),sha(bad)],before));
  });
  slice('S5-dtb', dir => {
    const path=join(dir,'owned.dtb');
    const strings=Buffer.from('model\0');
    const model=Buffer.from('ADF board\0');
    const struct=Buffer.concat([be(1),pad(Buffer.from([0])),be(3,model.length,0),pad(model),be(1),pad(Buffer.from('sensor\0')),be(2,2,9)]);
    const start=56, stringOffset=start+struct.length;
    const bytes=Buffer.concat([be(0xd00dfeed,stringOffset+strings.length,start,stringOffset,40,17,16,0,strings.length,struct.length),Buffer.alloc(16),struct,strings]);
    writeFileSync(path,bytes);
    const before=sha(path);
    check('S5-dtb.positive',()=>{
      const r=evidence('inspect-devicetree',path);
      assert.equal(r.summary.model,'ADF board');
      assert.deepEqual(r.nodes.map(x=>x.path),['/','/sensor']);
      assert.equal(r.coverage.examined_nodes,2); assert.equal(r.coverage.examined_properties,1);
      assert.equal(r.coverage.status,'complete'); assert.deepEqual(r.reservations,[]);
    });
    check('S5-dtb.negative',()=>refusal('inspect-devicetree',path,['--max-nodes','1'],'resource_constraint'));
    check('S5-dtb.integrity',()=>assert.equal(sha(path),before));
  });

  const elf64 = (size, type, programType, flags, segmentOffset, segmentBytes) => {
    const b=Buffer.alloc(size); b.set([0x7f,69,76,70,2,1,1]);
    b.writeUInt16LE(type,16); b.writeUInt16LE(62,18); b.writeUInt32LE(1,20);
    b.writeBigUInt64LE(64n,32); b.writeUInt16LE(64,52); b.writeUInt16LE(56,54);
    b.writeUInt16LE(1,56); b.writeUInt16LE(64,58);
    b.writeUInt32LE(programType,64); b.writeUInt32LE(flags,68);
    b.writeBigUInt64LE(BigInt(segmentOffset),72); b.writeBigUInt64LE(0x10000n,80);
    b.writeBigUInt64LE(BigInt(segmentBytes),96); b.writeBigUInt64LE(BigInt(segmentBytes),104);
    b.writeBigUInt64LE(BigInt(programType===4?4:4096),112);
    return b;
  };
  slice('S5-elf-notes',dir=>{
    const path=join(dir,'notes.elf'),bad=join(dir,'truncated.elf');
    const id=Buffer.from('adf123456789abcdef0123456789abcdef012345','hex');
    const note=Buffer.alloc(16+id.length);
    note.writeUInt32LE(4,0); note.writeUInt32LE(id.length,4); note.writeUInt32LE(3,8);
    note.write('GNU\0',12); id.copy(note,16);
    const padded=pad(note), b=elf64(120+padded.length,3,4,4,120,padded.length);
    padded.copy(b,120);
    writeFileSync(path,b); writeFileSync(bad,b.subarray(0,4));
    const before=[sha(path),sha(bad)];
    check('S5-elf-notes.positive',()=>{
      const r=evidence('inspect-elf-notes',path);
      assert.equal(r.format,'elf64'); assert.equal(r.byte_order,'little');
      assert.equal(r.tables.length,1); assert.equal(r.entries.length,1);
      const n=r.entries[0]; assert.equal(n.owner,'GNU'); assert.equal(n.type_name,'gnu_build_id');
      assert.equal(n.gnu.build_id_hex,id.toString('hex'));
      assert.equal(n.descriptor.sha256,hash(id)); assert.equal(n.descriptor.location.offset,136);
      assert.equal(r.coverage.status,'complete');
    });
    check('S5-elf-notes.negative',()=>refusal('inspect-elf-notes',bad));
    check('S5-elf-notes.integrity',()=>assert.deepEqual([sha(path),sha(bad)],before));
  });
  slice('S5-go',dir=>{
    const path=join(dir,'owned.elf'),empty=join(dir,'no-metadata.elf');
    const b=elf64(4096,2,1,6,0,4096);
    const blank=Buffer.from(b), offset=1024, version=Buffer.from('go1.26.0');
    const framed=Buffer.concat([Buffer.from('3077af0c9274080241e1c107e6d618e6','hex'),Buffer.from('path\tadf.local/owned\nmod\tadf.local/owned\t(devel)\t\nbuild\tGOOS=linux\n'),Buffer.from('f932433186182072008242104116d8f2','hex')]);
    assert.ok(framed.length<128);
    Buffer.from('ff20476f206275696c64696e663a','hex').copy(b,offset);
    b[offset+14]=8; b[offset+15]=2;
    Buffer.concat([Buffer.from([version.length]),version,Buffer.from([framed.length]),framed]).copy(b,offset+32);
    writeFileSync(path,b); writeFileSync(empty,blank);
    const before=[sha(path),sha(empty)];
    check('S5-go.positive',()=>{
      const r=evidence('inspect-go-binary',path), info=r.build_info;
      assert.equal(r.format,'elf'); assert.equal(info.header_offset,offset);
      assert.equal(info.encoding,'inline'); assert.equal(info.go_version,version.toString());
      assert.equal(info.module.path,'adf.local/owned'); assert.equal(info.module.main.version,'(devel)');
      assert.ok(info.module.settings.some(x=>x.key==='GOOS'&&x.value==='linux'));
      assert.equal(info.version_location.offset,offset+33);
      assert.equal(info.module_location.bytes,framed.length);
    });
    check('S5-go.negative',()=>{
      const r=evidence('inspect-go-binary',empty);
      assert.equal(r.build_info,null);
      assert.match(r.limitations.join(' '),/does not establish that the binary is not Go/);
    });
    check('S5-go.integrity',()=>assert.deepEqual([sha(path),sha(empty)],before));
  });
  slice('S5-pe-imports',dir=>{
    const path=join(dir,'owned.exe'),bad=join(dir,'foreign.exe');
    const b=Buffer.alloc(3072), opt=152, sec=392;
    b.write('MZ'); b.writeUInt32LE(128,60); b.write('PE\0\0',128);
    b.writeUInt16LE(0x8664,132); b.writeUInt16LE(1,134); b.writeUInt16LE(240,148);
    b.writeUInt16LE(0x20b,opt); b.writeBigUInt64LE(0x180000000n,opt+24);
    b.writeUInt32LE(16,opt+108); b.writeUInt32LE(1024,opt+60);
    b.writeUInt32LE(0x1000,opt+120); b.writeUInt32LE(40,opt+124);
    b.write('.idata',sec); b.writeUInt32LE(2048,sec+8); b.writeUInt32LE(0x1000,sec+12);
    b.writeUInt32LE(2048,sec+16); b.writeUInt32LE(1024,sec+20); b.writeUInt32LE(0x40000040,sec+36);
    const at=r=>r-0x1000+1024;
    b.writeUInt32LE(0x1040,at(0x1000)); b.writeUInt32LE(0x10a0,at(0x1000)+12); b.writeUInt32LE(0x1060,at(0x1000)+16);
    for(const r of [0x1040,0x1060]){b.writeBigUInt64LE(0x1080n,at(r)); b.writeBigUInt64LE(0x8000000000000007n,at(r)+8);}
    b.writeUInt16LE(3,at(0x1080)); b.write('OwnedFunction\0',at(0x1080)+2); b.write('owned.dll\0',at(0x10a0));
    const broken=Buffer.from(b); broken.write('ZZ');
    writeFileSync(path,b); writeFileSync(bad,broken);
    const before=[sha(path),sha(bad)];
    check('S5-pe-imports.positive',()=>{
      const r=evidence('inspect-pe-imports',path);
      assert.equal(r.bits,64); assert.equal(r.format,'pe32-plus'); assert.equal(r.coverage.status,'complete');
      assert.equal(r.imports.length,1); assert.equal(r.imports[0].name,'owned.dll');
      const [named,ordinal]=r.imports[0].functions;
      assert.equal(named.name,'OwnedFunction'); assert.equal(named.hint,3);
      assert.equal(ordinal.ordinal,7); assert.equal(ordinal.name,null); assert.deepEqual(r.delay_imports,[]);
    });
    check('S5-pe-imports.negative',()=>refusal('inspect-pe-imports',bad));
    check('S5-pe-imports.integrity',()=>assert.deepEqual([sha(path),sha(bad)],before));
  });
  slice('S5-entropy',dir=>{
    const path=join(dir,'owned.bin');
    const uniform=Buffer.from(Array.from({length:256},(_,i)=>i));
    writeFileSync(path,Buffer.concat([Buffer.alloc(512),uniform,uniform]));
    const before=sha(path);
    check('S5-entropy.positive',()=>{
      const r=evidence('inspect-byte-entropy',path,['--block-size','256']);
      assert.deepEqual(r.window,{offset:0,length:1024});
      assert.deepEqual(r.blocks.map(x=>x.entropy),[0,0,8,8]);
      assert.deepEqual(r.runs,[{offset:0,length:512,classification:'low'},{offset:512,length:512,classification:'high'}]);
      const sub=evidence('inspect-byte-entropy',path,['--block-size','256','--offset','512','--length','256']);
      assert.deepEqual(sub.window,{offset:512,length:256});
      assert.deepEqual(sub.blocks,[{offset:512,length:256,entropy:8}]);
      assert.equal(sub.file_entropy,r.file_entropy);
    });
    check('S5-entropy.negative',()=>{
      const r=invoke(['inspect-byte-entropy',path,'--block-size','300'],false);
      assert.equal(r.code,'invalid_request');
      assert.equal(sha(path),before);
    });
    check('S5-entropy.integrity',()=>assert.equal(sha(path),before));
  });
} finally {
  check('S5-batch.cleanup', () => { rmSync(root, {recursive:true, force:true}); assert.equal(existsSync(root), false); });
  for (const id of expected) if (!verdicts.some(v => v.id === id)) verdicts.push({id, verdict:'UNKNOWN', error:'Required condition did not execute'});
  for (const v of verdicts) console.log('REA_PHASE5_VERDICT', JSON.stringify(v));
  const pass = verdicts.filter(v => v.verdict === 'PASS').length;
  const exact = verdicts.length === expected.length && expected.every(id => verdicts.filter(v=>v.id===id).length===1);
  console.log('REA_PHASE5_BATCH', JSON.stringify({pass, required:expected.length, selected, exact, verdicts}));
  if (!exact || pass !== expected.length) process.exitCode = 1;
}
