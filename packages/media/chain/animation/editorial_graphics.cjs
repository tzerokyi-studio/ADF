const fs=require('node:fs');
const path=require('node:path');
const crypto=require('node:crypto');
function select(entries,{id,query='',category}={}) {
  if (id !== undefined) {
    const found=entries.filter(x=>x.id===id);
    if(found.length!==1)throw Error('unknown or ambiguous graphic: '+id);
    return found[0];
  }
  const normalize=s=>s.normalize('NFKD').replace(/\p{M}/gu,'').toLowerCase();
  const words=normalize(query).split(/\s+/).filter(Boolean);
  return entries.filter(x=>(!category||x.category===category)&&words.every(w=>normalize([x.id,x.category,x.description,x.when].join(' ')).includes(w))).map(({html,...meta})=>meta);
}
function load(){
 const groups=["focus","annotation","information","layout","finish"];
 return groups.flatMap(group=>{
  const data=JSON.parse(fs.readFileSync(path.join(__dirname,'resources','editorial_'+group+'.json'),'utf8'));
  if(data.license!=='CC0-1.0')throw Error('unexpected license');
  for(const x of data.entries){const bytes=Buffer.from(x.html,'utf8');const sha=crypto.createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');if(sha!==x.source_blob)throw Error('source blob mismatch '+x.id);}
  return data.entries;
 });
}
module.exports={select,load};
if(require.main===module){
 const [mode='search',arg='',category,...extra]=process.argv.slice(2);
 if(extra.length||!['search','get'].includes(mode)||(mode==='get'&&(!arg||category)))throw Error('usage: node editorial_graphics.cjs search [query] [category] | get ID');
 const entries=load();
 const result=mode==='get'?select(entries,{id:arg}):select(entries,{query:arg,category});
 console.log(JSON.stringify(result,null,2));
}
