"""Optional offline English speech providers; no install, network API or fallback."""
import argparse
import json
import math
import os
from pathlib import Path
import subprocess

def root():
    return Path(os.environ.get("ADF_AUDIO_HOME", Path.home() / ".local/share/adf/audio")).expanduser().resolve()

def required(p):
    if not p.is_file() or not p.stat().st_size:
        raise FileNotFoundError(f"missing local provider asset: {p}")
    return str(p)

def fresh(p):
    p = Path(p)
    if p.exists():
        raise FileExistsError(p)
    return p

def synthesize(text, output, voice="am_michael", speed=1.0, home=None):
    import numpy as np
    import soundfile as sf
    from kokoro_onnx import Kokoro, EspeakConfig
    import espeakng_loader
    home = Path(home or root())
    output = fresh(output)
    if not text.strip() or not math.isfinite(speed) or not 0.5 <= speed <= 2:
        raise ValueError("nonempty English text and speed 0.5..2 required")
    models = home / "models"
    engine = Kokoro(required(models / "kokoro-v1.0.onnx"),
                    required(models / "voices-v1.0.bin"),
                    espeak_config=EspeakConfig(lib_path=espeakng_loader.get_library_path(),
                                                data_path=espeakng_loader.get_data_path()))
    wave, rate = engine.create(text, voice=voice, speed=speed, lang="en-us")
    if wave.ndim != 1 or len(wave) == 0 or not np.isfinite(wave).all() or not np.any(wave):
        raise ValueError("invalid synthesized waveform")
    with output.open("xb") as f:
        sf.write(f, wave, rate, format="WAV", subtype="PCM_16")
    return {"provider":"kokoro-onnx","language":"en-us","voice":voice,"sample_rate":int(rate),"samples":len(wave)}

def recognize(audio, home=None):
    import numpy as np
    import sherpa_onnx
    models = Path(home or root()) / "models"
    model = models / "sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8"
    rec = sherpa_onnx.OfflineRecognizer.from_transducer(
        encoder=required(model / "encoder.int8.onnx"), decoder=required(model / "decoder.int8.onnx"),
        joiner=required(model / "joiner.int8.onnx"), tokens=required(model / "tokens.txt"),
        model_type="nemo_transducer", provider="cpu", num_threads=4)
    raw = subprocess.run(["ffmpeg","-nostdin","-v","error","-i",str(audio),"-f","f32le","-ac","1","-ar","16000","-"],
                         check=True, capture_output=True).stdout
    samples = np.frombuffer(raw, dtype="<f4")
    if not len(samples) or not np.isfinite(samples).all():
        raise ValueError("empty or invalid audio")
    stream = rec.create_stream()
    stream.accept_waveform(16000, samples)
    rec.decode_stream(stream)
    result = stream.result
    tokens, timestamps = list(result.tokens), list(result.timestamps)
    if len(tokens) != len(timestamps):
        raise ValueError("unaligned provider tokens")
    duration = len(samples) / 16000
    words = []
    for token, ts in zip(tokens, timestamps):
        ts = float(ts)
        if not math.isfinite(ts) or not 0 <= ts < duration:
            raise ValueError("token outside audio")
        if token.startswith((" ", "▁")) or not words:
            words.append({"text":token.lstrip(" ▁"),"start":ts})
        else:
            words[-1]["text"] += token
    words = [w for w in words if w["text"]]
    return {"provider":"sherpa-onnx/parakeet","text":result.text,"duration":duration,
            "tokens":[{"text":t,"start":float(s)} for t,s in zip(tokens,timestamps)],
            "word_start_candidates":words,
            "boundary":"observed token starts, not accepted word identity or measured word ends"}

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--home",type=Path,default=None)
    sub = p.add_subparsers(dest="command",required=True)
    t = sub.add_parser("tts"); t.add_argument("text"); t.add_argument("output",type=Path)
    t.add_argument("--voice",default="am_michael"); t.add_argument("--speed",type=float,default=1.0)
    a = sub.add_parser("asr"); a.add_argument("audio",type=Path); a.add_argument("output",type=Path)
    args = p.parse_args()
    if args.command == "tts":
        result = synthesize(args.text,args.output,args.voice,args.speed,args.home)
    else:
        output = fresh(args.output)
        result = recognize(args.audio,args.home)
        with output.open("x",encoding="utf8") as f:
            json.dump(result,f,ensure_ascii=False,indent=2)
    print(json.dumps(result,ensure_ascii=False))

if __name__ == "__main__":
    main()
