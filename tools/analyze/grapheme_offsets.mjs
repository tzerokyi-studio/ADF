export function graphemeOffsets(text, locale="und"){
  if(typeof text!=="string"||typeof locale!=="string"||!locale)throw new TypeError("invalid text or locale");
  const bytesByUnit=new Map([[0,0]]);
  let units=0,bytes=0;
  for(const ch of text){
    const cp=ch.codePointAt(0);
    if(cp>=0xD800&&cp<=0xDFFF)throw new RangeError("unpaired surrogate");
    units+=ch.length;
    bytes+=cp<=0x7F?1:cp<=0x7FF?2:cp<=0xFFFF?3:4;
    bytesByUnit.set(units,bytes);
  }
  const segmenter=new Intl.Segmenter(locale,{granularity:"grapheme"});
  const boundaries=[];
  for(const {index} of segmenter.segment(text)){
    if(!bytesByUnit.has(index))throw new Error("invalid provider boundary");
    boundaries.push({utf16:index,utf8:bytesByUnit.get(index)});
  }
  boundaries.push({utf16:units,utf8:bytes});
  return {locale:segmenter.resolvedOptions().locale,boundaries};
}
