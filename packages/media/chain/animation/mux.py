"""Mux an approved, pre-mixed PCM WAV to an exact 30fps picture without retiming."""
import hashlib
import json
import subprocess
import sys
import wave
from fractions import Fraction
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from frame_observation import verify_frame_grid


def run(*args):
    return subprocess.check_output(args)


def probe(path, stream):
    return json.loads(run("ffprobe", "-v", "error", "-select_streams", stream,
                          "-show_streams", "-show_frames", "-of", "json", str(path)))


def video_clock(path, frames):
    verify_frame_grid(path, frames, 30)
    return run("ffmpeg", "-v", "error", "-i", str(path), "-map", "0:v:0", "-c:v", "copy", "-f", "hash", "-hash", "sha256", "-")


def mux(picture, audio, output, frames):
    picture, audio, output = map(Path, (picture, audio, output))
    if output.exists() or type(frames) is not int or frames < 1:
        raise ValueError("new output and explicit frame count required")
    with wave.open(str(audio), "rb") as w:
        rate, count, channels = w.getframerate(), w.getnframes(), w.getnchannels()
        if w.getsampwidth() != 2 or channels not in (1, 2) or rate not in (24000, 44100, 48000):
            raise ValueError("approved PCM16 mono/stereo WAV required")
        pcm = w.readframes(count)
        if len(pcm) != count * channels * 2 or count * 30 != frames * rate:
            raise ValueError("audio must match picture duration exactly; explicitly prepare mix first")
    before = video_clock(picture, frames)
    subprocess.run(["ffmpeg", "-v", "error", "-n", "-i", str(picture), "-i", str(audio),
                    "-map", "0:v:0", "-map", "1:a:0", "-c:v", "copy", "-c:a", "aac",
                    "-b:a", "192k", str(output)], check=True)
    if video_clock(output, frames) != before:
        raise ValueError("picture stream changed")
    a = probe(output, "a:0")
    s = a["streams"][0]
    actual = int(s["duration_ts"]) * Fraction(s["time_base"])
    if int(s["sample_rate"]) != rate or int(s["channels"]) != channels or abs(actual-Fraction(count,rate)) > Fraction(1,30):
        raise ValueError("audio output clock mismatch")
    subprocess.run(["ffmpeg", "-v", "error", "-xerror", "-i", str(output), "-f", "null", "-"], check=True)
    return {"status":"PASS", "picture_packets_preserved":True, "frames":frames, "input_pcm_sha256":hashlib.sha256(pcm).hexdigest(),
            "input_samples_per_channel":count, "sample_rate":rate, "audio_duration":str(actual), "full_decode":True,
            "audio_semantic_acceptance":"UNKNOWN", "lossless_audio":False}


if __name__ == "__main__":
    if len(sys.argv) != 5:
        raise SystemExit("usage: mux.py PICTURE APPROVED_MIX.wav NEW_OUTPUT.mp4 FRAMES")
    print(json.dumps(mux(*sys.argv[1:4], int(sys.argv[4]))))
