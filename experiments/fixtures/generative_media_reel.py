"""One bounded source-free generation probe; reuse Media owners, not a new renderer."""
import array
import json
import math
from pathlib import Path
import subprocess
import sys
import wave

ROOT = Path(__file__).resolve().parents[2]
MEDIA = ROOT / "packages/media"
ANIM = MEDIA / "chain/animation"
GRAPH = MEDIA / "chain/graph"
sys.path.insert(0, str(MEDIA))
from sound_edit import automate_bed, contact_start
from caption_qc import check_cues
from render_preflight import exact_clip_metadata, comfy_api_graph
from sfx import synthesize
sys.path.insert(0, str(ANIM))
from mux import mux, video_clock
sys.path.insert(0, str(GRAPH))
from render import render


def run(*args):
    subprocess.run([str(a) for a in args], check=True)


def wavread(path):
    with wave.open(str(path), "rb") as f:
        assert (f.getnchannels(), f.getsampwidth(), f.getframerate()) == (1, 2, 48000)
        return array.array("h", f.readframes(f.getnframes()))


def wavwrite(path, samples):
    with wave.open(str(path), "wb") as f:
        f.setparams((1, 2, 48000, 0, "NONE", "not compressed"))
        f.writeframes(array.array("h", samples).tobytes())


def main(deps, output):
    output = Path(output).resolve()
    output.mkdir(parents=True, exist_ok=False)
    receipt = {"scope": "one 12-second illustrative ramp explainer; source-free generation, not 153-skill parity",
               "checks": {}, "unverified": ["actual external providers", "voice synthesis and dubbing",
                 "full production leaf behavior", "original-vs-candidate trials", "creative listening"]}
    try:
        clips = []
        words = [{"w": "A", "s": 0, "e": .2, "line": 0},
                 {"w": "heavy", "s": .2, "e": .8, "line": 0},
                 {"w": "box", "s": .8, "e": 1.5, "line": 0},
                 {"w": "Use", "s": 2, "e": 2.4, "line": 1},
                 {"w": "a", "s": 2.4, "e": 2.7, "line": 1},
                 {"w": "ramp", "s": 2.7, "e": 3.6, "line": 1}]
        for name, shots in (("cartoon2d", ANIM/"resources/cartoon2d/shots.js"),
                            ("cartoon3d", ANIM/"resources/cartoon3d/src/shots.js")):
            job = {"scene": name, "frames": 120, "shots": str(shots)}
            if name == "cartoon2d":
                job["words"] = words
            manifest = output/(name+".json")
            manifest.write_text(json.dumps(job))
            target = output/name
            run("node", ANIM/"batch.cjs", deps, target, "--job", manifest)
            observation = json.loads((target/"receipt.json").read_text())
            assert len(observation) == 1 and observation[0]["status"] == "PASS"
            receipt["checks"][name] = observation
            clips.append(target/name/"out.mp4")
        regular = next(Path("/usr/share/fonts").rglob("DejaVuSans.ttf"))
        bold = next(Path("/usr/share/fonts").rglob("DejaVuSans-Bold.ttf"))
        graph = output/"graph"
        receipt["checks"]["graph"] = render({"label": "Illustrative effort index", "values": [8, 6, 4, 2],
                    "labels": ["A", "B", "C", "D"], "dark": True}, graph, str(regular), str(bold))
        clips.append(graph/"out.mp4")
        rows = [(str(i), i*4, 4, 0, True) for i in range(len(clips))]
        receipt["checks"]["clip_metadata"] = exact_clip_metadata(rows, 30, 360)
        assert receipt["checks"]["clip_metadata"]["verdict"] == "PASS"
        cues = [("2d-a", 0, 2000, ["A heavy box"]), ("2d-b", 2000, 4000, ["Use a ramp"]),
                ("3d-a", 4000, 6000, ["A heavy box"]), ("3d-b", 6000, 8000, ["Use a ramp"])]
        receipt["checks"]["captions"] = check_cues(cues, duration_ms=12000, overlap="reject",
                                                     max_lines=2, max_chars=32, max_cps=18)
        assert receipt["checks"]["captions"]["verdict"] == "PASS"
        assert not receipt["checks"]["captions"]["warnings"]
        classes = {"load": {"inputs": {}, "outputs": 1}, "save": {"inputs": {"image": "link"}, "outputs": 0}}
        workflow = {"load": {"class_type":"load","inputs":{}},
                    "save":{"class_type":"save","inputs":{"image":["load",0]}}}
        receipt["checks"]["graph_schema_fixture"] = comfy_api_graph(workflow, classes)
        assert receipt["checks"]["graph_schema_fixture"]["verdict"] == "PASS"
        listing = output/"concat.txt"
        listing.write_text("".join("file '"+p.relative_to(output).as_posix()+"'\n" for p in clips))
        picture = output/"picture.mp4"
        run("ffmpeg", "-nostdin", "-v", "error", "-f", "concat", "-safe", "1", "-i", listing,
            "-vf", "setpts=N/30/TB", "-r", "30", "-an", "-c:v", "libx264", "-threads", "4",
            "-pix_fmt", "yuv420p", picture)
        video_clock(picture, 360)
        rate = 48000
        n = rate*12
        synthesize("room-tone", output/"bed.wav", seconds=12, seed=17)
        raw = wavread(output/"bed.wav")
        accepted = [(i/32768)*.12 for i in raw]
        auto = automate_bed(accepted, [("reveal", 2*rate, 3*rate), ("reveal", 6*rate, 7*rate)],
                             rate, {"reveal": ("under", "1/10", 6, "1/20", "1/10")})
        assert auto["verdict"] == "PASS" and len(auto["pcm"]) == n
        check_at = next(i for i in range(2*rate, 3*rate) if accepted[i] != 0)
        assert abs(20*math.log10(abs(auto["pcm"][check_at]/accepted[check_at]))+6) < 1e-8
        wavwrite(output/"ducked.wav", [round(x*32768) for x in auto["pcm"]])
        fx = [0]*n
        placements = []
        for kind, target in (("impact", rate), ("whoosh", 4*rate), ("success", 9*rate)):
            synthesize(kind, output/(kind+".wav"), seed=17)
            sound = wavread(output/(kind+".wav"))
            peak = max(range(len(sound)), key=lambda i: abs(sound[i]))
            place = contact_start(target, peak, len(sound), n)
            assert place["verdict"] == "PASS"
            start = place["start"]
            for i, sample in enumerate(sound):
                fx[start+i] += round(sample*.24)
            placements.append({"effect":kind,"target_sample":target,"measured_peak_offset":peak,
                               "start_sample":start})
        wavwrite(output/"fx.wav", fx)
        mixed = output/"mix.wav"
        run("ffmpeg", "-nostdin", "-v", "error", "-i", output/"ducked.wav", "-i", output/"fx.wav",
            "-filter_complex", "[0:a][1:a]amix=inputs=2:normalize=0:duration=first",
            "-c:a", "pcm_s16le", mixed)
        actual = wavread(mixed)
        expected = [b+c for b,c in zip(wavread(output/"ducked.wav"), fx)]
        assert len(actual) == n and max(abs(x-y) for x,y in zip(actual, expected)) <= 1
        receipt["checks"]["audio"] = {"status":"PASS","sample_count":n,"duck_db":-6,"placements":placements,
                                      "max_pcm_error":max(abs(x-y) for x,y in zip(actual, expected))}
        receipt["checks"]["mux"] = mux(picture, mixed, output/"integrated.mp4", 360)
        receipt["status"] = "PASS_SCOPED"
    except Exception as exc:
        receipt["status"] = "FAIL_OR_BLOCKED"
        receipt["error"] = str(exc)
        raise
    finally:
        (output/"integration-receipt.json").write_text(json.dumps(receipt, indent=2))
        print(json.dumps(receipt, ensure_ascii=False))


if __name__ == "__main__":
    main(*sys.argv[1:])
