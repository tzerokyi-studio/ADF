"""Render an accepted graph spec using the existing scene/raster owner, no upstream skill."""
import argparse
import hashlib
import json
import subprocess
import sys
from fractions import Fraction
from pathlib import Path
from graph import scene, raster, W, H

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from frame_observation import verify_frame_grid


def render(spec, out, regular, bold):
    if not isinstance(spec, dict) or not {"values", "label", "labels"} <= spec.keys() or set(spec)-{"values", "label", "labels", "final", "dark", "hold"}:
        raise ValueError("graph spec fields")
    values, labels = spec["values"], spec["labels"]
    if (not isinstance(values, list) or not 2 <= len(values) <= 120 or
            not isinstance(labels, list) or len(labels) != len(values) or
            any(not isinstance(x, str) for x in labels) or not isinstance(spec["label"], str) or
            type(spec.get("dark", False)) is not bool):
        raise ValueError("graph values/labels")
    final = spec.get("final")
    if final is not None and type(final) not in (int, float):
        raise ValueError("final")
    hold = Fraction(str(spec.get("hold", 0)))
    if not 0 <= hold <= 60:
        raise ValueError("hold")
    sample = scene(values, final)
    duration = Fraction(4) + hold
    frames = -(-duration.numerator * 30 // duration.denominator)
    def draw(i):
        return raster(sample, i/30, spec["label"], labels, regular, bold, spec.get("dark", False))
    mid = frames // 2
    def digest(i):
        return hashlib.sha256(draw(i).tobytes()).hexdigest()
    first, middle, last, repeat = map(digest, [0, mid, frames-1, mid])
    if middle != repeat or first == last:
        raise ValueError("frame identity")
    out = Path(out)
    out.mkdir(parents=True, exist_ok=False)
    video = out / "out.mp4"
    cmd = ["ffmpeg", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", "30", "-i", "-", "-c:v", "libx264", "-threads", "4", "-crf", "18", "-pix_fmt", "yuv420p", str(video)]
    with subprocess.Popen(cmd, stdin=subprocess.PIPE) as proc:
        try:
            for i in range(frames):
                proc.stdin.write(draw(i).tobytes())
        finally:
            proc.stdin.close()
        if proc.wait():
            raise RuntimeError("encode failed")
    try:
        verify_frame_grid(video, frames, 30, geometry=(W, H))
    except ValueError as e:
        raise RuntimeError("frame clock") from e
    subprocess.run(["ffmpeg", "-v", "error", "-xerror", "-i", str(video), "-f", "null", "-"], check=True)
    draw(frames-1).save(out/"preview.png")
    receipt = {"status":"PASS", "frames":frames, "fps":30, "size":[W,H], "repeat_frame":True, "full_decode":True, "semantic_parity":"UNKNOWN", "spec":spec}
    (out/"receipt.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2))
    return receipt


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("spec", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("--regular", required=True)
    p.add_argument("--bold", required=True)
    a = p.parse_args()
    print(json.dumps(render(json.loads(a.spec.read_text()), a.output, a.regular, a.bold), ensure_ascii=False))
