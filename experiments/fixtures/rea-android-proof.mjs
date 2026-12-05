import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';

const rea='/opt/provider/node_modules/.bin/rea';
const apk='/opt/proof/ApiDemos-debug.apk';
const className='io.appium.android.apis.ApiDemos';
const hash=()=>createHash('sha256').update(readFileSync(apk)).digest('hex');
const digest=hash();
assert.equal(digest,'a9eecf37b26cd084855c530db81c2bb1b91f4c1b095a04f47aa7c20e2791f686');
function run(args,label,ok=true){
  const p=spawnSync(rea,[...args,'--json'],{encoding:'utf8',timeout:180000,maxBuffer:32*1024*1024});
  if(p.error || (p.status===0)!==ok){
    console.error('REA_ANDROID_FAILURE',JSON.stringify({args,status:p.status,signal:p.signal,error:String(p.error||''),stdout:p.stdout,stderr:p.stderr}));
    throw new Error(label);
  }
  const e=JSON.parse(p.stdout);
  console.log('REA_ANDROID_RECORD',label,JSON.stringify(e));
  return e;
}
function evidence(e,operation){
  assert.match(e.evidence_id,/^ev_[0-9a-f]{64}$/);
  assert.equal(e.subject.identity.sha256,digest);
  assert.equal(e.provider.id,'jadx');
  assert.equal(e.provider.version,'0.7.1');
  assert.equal(e.operation,operation);
  return e.normalized_result;
}
run(['doctor','--provider','jadx'],'doctor');
const pkg=run(['inspect-android-package',apk],'package');
const p=evidence(pkg,'inspect_android_package');
assert.equal(p.package_name,'io.appium.android.apis');
assert.equal(p.version_name,'6.0.18');
assert.equal(p.min_sdk,'26');
assert.equal(p.target_sdk,'33');
assert.equal(p.manifest.status,'complete');
assert.ok(p.permissions.includes('android.permission.INTERNET'));
assert.equal(p.signature_verification,'not_performed');
assert.ok(p.components.items.some(x=>x.name==='io.appium.android.apis.app.FragmentLayout$DetailsActivity'));
console.log('REA_ANDROID_PACKAGE_PASS',JSON.stringify({digest,evidence:pkg.evidence_id,components:p.components.items.length}));
const search=run(['search-android-classes',apk,'ApiDemos'],'search');
assert.ok(evidence(search,'search_android_classes').matches.includes(className));
const cls=run(['inspect-android-class',apk,className],'class');
assert.ok(evidence(cls,'inspect_android_class').methods.some(x=>x.name==='onCreate'));
const method=run(['inspect-android-method',apk,className,'onCreate'],'method');
const m=evidence(method,'inspect_android_method');
assert.equal(m.representation,'java');
assert.equal(m.body_status,'available');
assert.equal(m.source.status,'complete');
assert.equal(m.method.dex_descriptor,'(Landroid/os/Bundle;)V');
assert.ok(m.source.text.includes('getIntent()'));
assert.ok(m.source.text.includes('setListAdapter'));
const refs=run(['trace-android-references',apk,className,'--method-name','activityIntent'],'references');
assert.ok(evidence(refs,'trace_android_references').total>0);
const missing=run(['inspect-android-method',apk,className,'adf_missing_method'],'missing',false);
assert.ok(['invalid_request','not_found'].includes(missing.code),missing.code);
assert.equal(hash(),digest);
console.log('REA_ANDROID_STATIC_PASS',JSON.stringify({digest,package:pkg.evidence_id,search:search.evidence_id,class:cls.evidence_id,method:method.evidence_id,references:refs.evidence_id,missing:missing.code}));
