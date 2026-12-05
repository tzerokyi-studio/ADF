"""Opt-in runner smoke test, no model download. Retains all local evidence."""
import json
from pathlib import Path
import re
import subprocess
import sys
import importlib.metadata
from local import synthesize, recognize, root

def run(*args):
    return subprocess.run(args,check=True,capture_output=True,text=True).stdout

def norm(text):
    return re.findall(r"[a-z0-9]+",text.lower())

def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True,exist_ok=False)
    receipt = {"model_root":str(root()),"packages":{p:importlib.metadata.version(p) for p in ("kokoro-onnx","sherpa-onnx","numpy","soundfile","scipy")},"checks":{}}
    try:
        phrase = "The blue ball moves up the stairs."
        wav = out / "voice.wav"
        receipt["checks"]["tts"] = synthesize(phrase,wav)
        heard = recognize(wav)
        (out/"words.json").write_text(json.dumps(heard,indent=2))
        receipt["checks"]["asr"] = heard
        if norm(heard["text"]) != norm(phrase):
            raise ValueError("fixture transcript mismatch")
        starts = [w["start"] for w in heard["word_start_candidates"]]
        if not starts or any(b<a for a,b in zip(starts,starts[1:])):
            raise ValueError("missing or reversed observed word starts")
        mix = out / "mix.wav"
        run("ffmpeg","-nostdin","-v","error","-i",str(wav),"-f","lavfi","-i","sine=frequency=660:sample_rate=24000:duration=0.16",
            "-filter_complex","[1:a]volume=0.12,afade=t=out:st=0.04:d=0.12,adelay=400[s];[0:a][s]amix=inputs=2:duration=first:normalize=0,alimiter=limit=0.95:latency=1[m]",
            "-map","[m]","-c:a","pcm_s16le",str(mix))
        import soundfile as sf
        import numpy as np
        original,sr=sf.read(wav); mixed,mr=sf.read(mix)
        if sr!=mr or len(original)!=len(mixed) or np.array_equal(original,mixed) or not np.isfinite(mixed).all():
            raise ValueError("mix duration or signal check")
        run("ffmpeg","-nostdin","-v","error","-xerror","-i",str(mix),"-f","null","-")
        receipt["checks"]["mix"]={"samples":len(mixed),"sample_rate":mr,"changed":True,"decode":"PASS"}
        receipt["status"]="PASS"
    except Exception as e:
        receipt["status"]="FAIL_OR_BLOCKED"
        receipt["reason"]=repr(e)
        raise
    finally:
        (out/"receipt.json").write_text(json.dumps(receipt,indent=2))
        print(json.dumps(receipt,ensure_ascii=False))
        print("LOCAL_RESULTS="+str(out))

if __name__ == "__main__":
    main()
