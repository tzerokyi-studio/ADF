"""Scoped display-referred RGB patch matching and .cube generation."""
from math import isfinite
from statistics import median

LUMA = (0.2126, 0.7152, 0.0722)
SPACE = 'rec709-display-gamma24'


def _rgb(pixel):
    if len(pixel) != 3 or any(not isfinite(v) or not 0 <= v <= 1 for v in pixel):
        raise ValueError('expected finite normalized RGB')
    return tuple(float(v) for v in pixel)


def _gains(gains):
    if len(gains) != 3 or any(not isfinite(v) or not 0.125 <= v <= 8 for v in gains):
        raise ValueError('gain outside bounded domain')
    return tuple(gains)


def clamp(v):
    return min(1., max(0., v))


def luma(rgb):
    return sum(v * w for v, w in zip(rgb, LUMA))


def display_linear(pixel):
    return tuple(v ** 2.4 for v in pixel)


def map_linear_luma(lin, target, saturation=1.):
    """Shared linear-light tone/chroma operation; report overflow and compression."""
    y = luma(lin)
    if target > 1:
        return (1., 1., 1.), True, False
    if y == 0:
        return (target ** (1 / 2.4),) * 3, False, False
    scaled = tuple(target + saturation * (v * target / y - target) for v in lin)
    k = 1.
    for v in scaled:
        if v > 1:
            k = min(k, (1 - target) / (v - target))
        elif v < 0:
            k = min(k, target / (target - v))
    out = tuple(clamp(target + k * (v - target)) ** (1 / 2.4) for v in scaled)
    return out, False, k < 1


def _transform(pixel, gains, gamma, saturation):
    lin = tuple(v * g for v, g in zip(display_linear(pixel), gains))
    return map_linear_luma(lin, luma(lin) ** gamma, saturation)


def transform(pixel, gains=(1., 1., 1.), gamma=1., saturation=1.):
    """Return RGB, unrecoverable luminance overflow, gamut compression flag."""
    if not isfinite(gamma) or not 0.25 <= gamma <= 4 or not isfinite(saturation) or not 0 <= saturation <= 2:
        raise ValueError('invalid tone/saturation')
    return _transform(_rgb(pixel), _gains(gains), gamma, saturation)


def _patch(pixels):
    rows = tuple(_rgb(p) for p in pixels)
    if not rows:
        raise ValueError('empty patch')
    return rows


def _center(patch):
    return tuple(median(p[c] for p in patch) for c in range(3))


def fit_patch_match(pairs, *, source_space, target_space, max_gain_spread, max_overflow=0., guard_pixels=()):
    """Pairs are approved corresponding source/reference patches, one per observed frame.

    Guard pixels are additional representative source samples for overflow checks.
    This is not automatic patch selection, camera profiling or semantic matching.
    """
    if source_space != SPACE or target_space != SPACE:
        return {'status': 'UNKNOWN', 'reason': 'common declared display space required'}
    if not isfinite(max_gain_spread) or max_gain_spread < 0 or not 0 <= max_overflow <= 1:
        raise ValueError('invalid caller policy')
    pairs = tuple((_patch(s), _patch(t)) for s, t in pairs)
    if not pairs:
        return {'status': 'UNKNOWN', 'reason': 'no paired observations'}
    guards = tuple(_rgb(p) for p in guard_pixels)
    centers = tuple((_center(s), _center(t)) for s, t in pairs)
    if any(not 0.02 < v < 0.98 for pair in centers for p in pair for v in p):
        return {'status': 'UNKNOWN', 'reason': 'patch center near endpoint'}
    estimates = tuple(tuple((t[c] / s[c]) ** 2.4 for c in range(3)) for s, t in centers)
    spread = max(max(g[c] for g in estimates) - min(g[c] for g in estimates) for c in range(3))
    if spread > max_gain_spread:
        return {'status': 'SPLIT', 'gain_spread': spread}
    proposed = tuple(median(g[c] for g in estimates) for c in range(3))

    def evaluate(gains):
        errors = []
        overflow = compressed = count = 0
        for src, ref in pairs:
            rows = [_transform(p, gains, 1., 1.) for p in src]
            actual, expected = _center([r[0] for r in rows]), _center(ref)
            errors.append(sum(abs(a - b) for a, b in zip(actual, expected)) / 3)
            overflow += sum(r[1] for r in rows)
            compressed += sum(r[2] for r in rows)
            count += len(rows)
        for pixel in guards:
            _, clipped, squeezed = _transform(pixel, gains, 1., 1.)
            overflow += clipped
            compressed += squeezed
            count += 1
        return median(errors), max(errors), overflow / count, compressed / count

    identity = (1., 1., 1.)
    before = evaluate(identity)
    best = (before, identity)
    for i in range(1, 16):
        gains = tuple(1 + (g - 1) * i / 10 for g in proposed)
        if any(not 0.125 <= g <= 8 for g in gains):
            continue
        metrics = evaluate(gains)
        if metrics[2] <= max_overflow and metrics[1] <= before[1] + 1e-12 and metrics[0] < best[0][0] - 1e-12:
            best = (metrics, gains)
    after, gains = best
    return {'status': 'IMPROVED' if gains != identity else 'IDENTITY', 'gains': gains,
            'before': before, 'after': after, 'gain_spread': spread,
            'paired_frames': len(pairs), 'guard_count': len(guards)}


def cube_grid(size):
    if type(size) is not int or not 2 <= size <= 65:
        raise ValueError('invalid lattice size')
    axis = [i / (size - 1) for i in range(size)]
    return ((r,g,b) for b in axis for g in axis for r in axis)


def bake_cube(operation, *, size=33):
    """Serialize any approved unit-domain RGB operation, red fastest."""
    if type(size) is not int or not 2 <= size <= 65:
        raise ValueError('invalid lattice size')
    lines = [f'LUT_3D_SIZE {size}', 'DOMAIN_MIN 0 0 0', 'DOMAIN_MAX 1 1 1']
    for pixel in cube_grid(size):
        out = _rgb(operation(pixel))
        lines.append(' '.join(f'{v:.9f}' for v in out))
    return '\n'.join(lines) + '\n'


def cube_text(gains=(1., 1., 1.), gamma=1., saturation=1., *, size=33):
    """Bake the same transform using the shared serializer."""
    transform((0., 0., 0.), gains, gamma, saturation)
    return bake_cube(lambda p: _transform(p, gains, gamma, saturation)[0], size=size)
