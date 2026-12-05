export function assessMutableAliases(roots,nodes,complete){
  const unknown=reason=>({state:"UNKNOWN",reason,sharedMutable:[]});
  const name=x=>typeof x==="string"&&x.length>0;
  if(!Array.isArray(roots)||roots.length<2||!Array.isArray(nodes)||typeof complete!=="boolean")return unknown("invalid scope");
  const owners=new Set(),graph=new Map();
  for(const r of roots){
    if(!r||!name(r.owner)||!name(r.root)||owners.has(r.owner))return unknown("invalid root");
    owners.add(r.owner);
  }
  for(const n of nodes){
    if(!n||!name(n.id)||graph.has(n.id)||![true,false,null].includes(n.mutable)||!Array.isArray(n.children)||!n.children.every(name))return unknown("invalid node");
    graph.set(n.id,n);
  }
  let unresolved=!complete;
  const reached=new Map();
  for(const {owner,root} of roots){
    const todo=[root],seen=new Set();
    while(todo.length){
      const id=todo.pop();
      if(seen.has(id))continue;
      seen.add(id);
      const n=graph.get(id);
      if(!n){unresolved=true;continue;}
      if(!reached.has(id))reached.set(id,[]);
      reached.get(id).push(owner);
      for(const c of n.children)todo.push(c);
    }
  }
  const sharedMutable=[];
  for(const [id,list] of reached){
    if(list.length<2)continue;
    const n=graph.get(id);
    if(n.mutable===true)sharedMutable.push({id,owners:[...list].sort()});
    if(n.mutable===null)unresolved=true;
  }
  sharedMutable.sort((a,b)=>a.id<b.id?-1:a.id>b.id?1:0);
  return {state:sharedMutable.length?"FAIL":unresolved?"UNKNOWN":"PASS",sharedMutable};
}
