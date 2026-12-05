"""Actual image transform, identical bytes, cold/warm and total costs."""
import io
import json
import statistics
import tempfile
import time
from pathlib import Path
from PIL import Image, ImageFilter, __version__
from content_cache import reuse


def transform(data):
    with Image.open(io.BytesIO(data)) as image:
        out = image.convert('RGB').resize((900, 900)).filter(ImageFilter.GaussianBlur(5))
        buffer = io.BytesIO()
        out.save(buffer, format='PNG')
        return buffer.getvalue()


def main():
    buffer = io.BytesIO()
    Image.effect_noise((1800, 1800), 70).save(buffer, format='PNG')
    source = buffer.getvalue()
    expected = transform(source)
    direct, cold, warm = [], [], []
    for _ in range(7):
        with tempfile.TemporaryDirectory() as root:
            def run(enabled):
                start = time.perf_counter_ns()
                r = reuse(Path(root), source, f'pillow:{__version__}:resize-blur:v1', b'900x900;r5;png', transform, enabled=enabled)
                ms = (time.perf_counter_ns() - start) / 1e6
                assert r.value == expected
                return ms, r.status
            d, ds = run(False)
            c, cs = run(True)
            w, ws = run(True)
            assert (ds, cs, ws) == ('bypass', 'miss-stored', 'hit')
            direct.append(d); cold.append(c); warm.append(w)
    print(json.dumps({'pillow': __version__, 'input_bytes': len(source), 'result_bytes': len(expected),
                      'direct_ms': direct, 'cold_ms': cold, 'warm_ms': warm,
                      'median_ms': {k: round(statistics.median(v), 3) for k,v in [('direct',direct),('cold',cold),('warm',warm)]}}, indent=2))


if __name__ == '__main__':
    main()
