import { assessMutableAliases } from "./mutable_aliases.mjs";

function trial(assess){
  const checks=[],check=(n,ok)=>{if(!ok)throw Error("FAIL "+n);checks.push(n);};
  const r=(owner,root)=>({owner,root}),n=(id,mutable,children=[])=>({id,mutable,children});
  const roots=[r("A","a"),r("B","b")];
  const run=(nodes,complete=true,rs=roots)=>assess(rs,nodes,complete);
  check("shared immutable leaf allowed",run([n("a",true,["t"]),n("b",true,["t"]),n("t",false)]).state==="PASS");
  check("separate mutable roots still alias shared child",run([n("a",true,["t"]),n("b",true,["t"]),n("t",true)]).state==="FAIL");
  check("immutable wrapper does not make child immutable",run([n("a",true,["w"]),n("b",true,["w"]),n("w",false,["t"]),n("t",true)]).sharedMutable[0].id==="t");
  check("shared mutable root is detected",run([n("a",true)],true,[r("A","a"),r("B","a")]).state==="FAIL");
  check("cycles terminate and deduplicate reachability",run([n("a",true,["t"]),n("b",true,["t"]),n("t",true,["t","t"])]).sharedMutable[0].owners.join(",")==="A,B");
  check("missing reachable node is unknown",run([n("a",true,["x"]),n("b",true)]).state==="UNKNOWN");
  check("unknown shared mutability is unknown",run([n("a",true,["x"]),n("b",true,["x"]),n("x",null)]).state==="UNKNOWN");
  check("known alias survives incomplete graph",run([n("a",true,["x"]),n("b",true,["x"]),n("x",true)],false).state==="FAIL");
  check("incomplete graph cannot pass",run([n("a",true),n("b",true)],false).state==="UNKNOWN");
  check("duplicate node identity is rejected",run([n("a",true),n("a",false),n("b",true)]).state==="UNKNOWN");
  function observe(objects,mutable){
    const ids=new Map(),rows=[];
    function visit(obj){
      if(ids.has(obj))return ids.get(obj);
      const id="o"+ids.size;ids.set(obj,id);
      const row=n(id,mutable(obj));rows.push(row);
      for(const value of Object.values(obj))if(value&&typeof value==="object")row.children.push(visit(value));
      return id;
    }
    const rs=objects.map((obj,i)=>r(String(i),visit(obj)));
    return assess(rs,rows,true);
  }
  const shared={count:1},a={inventory:shared},b={...a};
  check("actual shallow JS copy aliases nested object",observe([a,b],()=>true).state==="FAIL");
  b.inventory.count=9;check("actual mutation propagates across shallow copies",a.inventory.count===9);
  const c={inventory:{...a.inventory}};
  check("actual independent nested copy isolates the modeled graph",observe([a,c],()=>true).state==="PASS");
  c.inventory.count=10;check("actual independent mutation does not propagate",a.inventory.count===9);
  let exhaustive=0;
  for(let mask=0;mask<512;mask++){
    const names=["a","b","c"],edges=names.map((_,i)=>names.map((_,j)=>Boolean(mask&(1<<(i*3+j)))));
    const reach=edges.map((row,i)=>row.map((v,j)=>v||i===j));
    for(let k=0;k<3;k++)for(let i=0;i<3;i++)for(let j=0;j<3;j++)reach[i][j]=reach[i][j]||(reach[i][k]&&reach[k][j]);
    for(let mut=0;mut<8;mut++){
      const nodes=names.map((id,i)=>n(id,Boolean(mut&(1<<i)),names.filter((_,j)=>edges[i][j])));
      const expected=names.filter((_,i)=>reach[0][i]&&reach[1][i]&&Boolean(mut&(1<<i)));
      const actual=run(nodes);
      if(actual.state!==(expected.length?"FAIL":"PASS")||JSON.stringify(actual.sharedMutable.map(x=>x.id))!==JSON.stringify(expected))throw Error("oracle mismatch");
      exhaustive++;
    }
  }
  check("exhaustive directed graph and mutable-mask oracle",exhaustive===4096);
  return {passed:checks.length,exhaustive,checks};
}

console.log(JSON.stringify(trial(assessMutableAliases),null,2));
