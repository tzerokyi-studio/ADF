import assert from 'node:assert/strict';
import {readdirSync,readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import * as helpers from './style-effects.mjs';

const dir = new URL('./style-quarks/', import.meta.url);
const files = readdirSync(dir).filter(x=>x.endsWith('.json')).sort();
assert.equal(files.length,99,'preserve existing reviewed style population');
const ids=new Set(), linked=new Set(), referenceOnly=[];
let edges=0;
for(const file of files){
  const q=JSON.parse(readFileSync(new URL(file,dir),'utf8'));
  assert.equal(q.schema,'media.style-recipe.candidate.v1',file);
  assert.equal(q.id,file.slice(0,-5),file);
  assert.ok(!ids.has(q.id),'duplicate style '+q.id); ids.add(q.id);
  assert.ok(q.source.repository && /^[a-f0-9]{40}$/.test(q.source.revision)
    && q.source.path && q.source.reviewed,'source identity '+q.id);
  assert.ok(typeof q.effect==='string' && q.effect.trim() && Array.isArray(q.methods)
    && q.methods.length && q.methods.every(x=>typeof x==='string' && x.trim()),q.id);
  assert.ok(typeof q.acceptance==='string' && q.acceptance.trim()
    && typeof q.boundary==='string' && q.boundary.trim(),q.id);
  assert.equal(q.status,'UNVERIFIED',q.id+' no inferred render promotion');
  assert.ok(Array.isArray(q.available_helpers),q.id);
  const local=new Set();
  if(!q.available_helpers.length)referenceOnly.push(q.id);
  for(const h of q.available_helpers){
    assert.equal(fileURLToPath(new URL(h.path,new URL(file,dir))),
      fileURLToPath(new URL('./style-effects.mjs',import.meta.url)),q.id+' helper owner');
    assert.equal(typeof helpers[h.symbol],'function',q.id+' dangling helper '+h.symbol);
    assert.ok(!local.has(h.symbol),q.id+' duplicate helper '+h.symbol);
    local.add(h.symbol);linked.add(h.symbol);edges++;
  }
}
console.log(JSON.stringify({styles:ids.size,helper_edges:edges,
  distinct_linked_helpers:linked.size,reference_only:referenceOnly,
  unlinked_exports:Object.keys(helpers).filter(x=>!linked.has(x)).sort(),
  semantic_render:'UNKNOWN'}));
