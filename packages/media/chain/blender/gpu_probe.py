"""Run inside Blender on the actual render runner; no host mutations."""
import json
import sys
import time
from pathlib import Path
import bpy
import gpu
sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from gpu_readiness import raster_ready

out_arg, expected = sys.argv[sys.argv.index("--") + 1:]
out = Path(out_arg).resolve()
if out.exists() or not out.parent.is_dir() or out.suffix.lower() != ".png":
    raise RuntimeError("Require a fresh PNG path in approved existing scratch directory")
scene = bpy.context.scene
scene.render.engine = "BLENDER_WORKBENCH"
scene.render.resolution_x = 320
scene.render.resolution_y = 180
scene.render.resolution_percentage = 100
scene.display.render_aa = "OFF"
scene.render.image_settings.file_format = "PNG"
scene.render.filepath = str(out)
start = time.monotonic()
bpy.ops.render.render(write_still=True)
vendor = gpu.platform.vendor_get()
renderer = gpu.platform.renderer_get()
backend = gpu.platform.backend_type_get()
rendered = out.is_file() and out.stat().st_size > 100
passed = raster_ready(vendor, renderer, backend, expected, rendered)
print(json.dumps(dict(engine=scene.render.engine, version=bpy.app.version_string,
    vendor=vendor, renderer=renderer, backend=backend, expected_backend=expected,
    rendered=rendered, seconds=time.monotonic()-start,
    verdict="PASS" if passed else "FAIL")), flush=True)
if not passed:
    raise RuntimeError("GPU readiness failed; do not silently fall back to CPU")
