import { graphemeOffsets } from "./grapheme_offsets.mjs";

function trial(graphemeOffsets){
  const checks=[],check=(n,ok)=>{if(!ok)throw Error("FAIL "+n);checks.push(n)};
  const equal=(x,y)=>JSON.stringify(x)===JSON.stringify(y);
  const pairs=s=>graphemeOffsets(s).boundaries.map(x=>[x.utf16,x.utf8]);
  check("empty text boundary",equal(pairs(""),[[0,0]]));
  check("ASCII",equal(pairs("ab"),[[0,0],[1,1],[2,2]]));
  check("decomposed Yoruba tone and underdot",equal(pairs("e\u0323\u0301!"),[[0,0],[3,5],[4,6]]));
  check("decomposed Hangul syllable",equal(pairs("\u1100\u1161나"),[[0,0],[2,6],[3,9]]));
  check("Bengali conjunct",equal(graphemeOffsets("ক্ষ!", "bn").boundaries.map(x=>[x.utf16,x.utf8]),[[0,0],[3,9],[4,10]]));
  check("emoji ZWJ sequence",equal(pairs("👩‍💻x"),[[0,0],[5,11],[6,12]]));
  check("regional indicator flag",equal(pairs("🇰🇷"),[[0,0],[4,8]]));
  check("CRLF remains a single cluster",equal(pairs("a\r\nb"),[[0,0],[1,1],[3,3],[4,4]]));
  check("canonical equivalents retain their own offsets",equal(pairs("é"),[[0,0],[1,2]])&&equal(pairs("e\u0301"),[[0,0],[2,3]]));
  for(const s of ["\uD800","\uDC00","a\uD800b"]){
    let rejected=false;try{graphemeOffsets(s)}catch(e){rejected=e instanceof RangeError}
    check("reject unpaired surrogate "+checks.length,rejected);
  }
  const pieces=["a","é","e\u0301","나","ক্ষ","👩‍💻","\r\n","🇰🇷"];
  let exhaustive=0;
  for(const a of pieces)for(const b of pieces)for(const c of pieces){
    const s=a+b+c,actual=graphemeOffsets(s).boundaries;
    const expected=[...new Intl.Segmenter("und",{granularity:"grapheme"}).segment(s)].map(v=>v.index).concat(s.length);
    const wanted=expected.map(i=>({utf16:i,utf8:encodeURIComponent(s.slice(0,i)).replace(/%[0-9A-F]{2}/g,"x").length}));
    if(!equal(actual,wanted))throw Error("offset oracle mismatch");
    exhaustive++;
  }
  check("512 native segmentation and independent byte-length cases",exhaustive===512);
  return {passed:checks.length,exhaustive,checks};
}
console.log(JSON.stringify(trial(graphemeOffsets),null,2));
