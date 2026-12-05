"""Assess sRGB contrast at explicitly selected, aligned opaque pixel pairs."""
import math
from fractions import Fraction


_LINEAR = tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
                for v in (i / 255 for i in range(256)))


def _luminance(rgb):
    r, g, b = (_LINEAR[v] for v in rgb)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def assess(painted, backdrop, mask, *, size, threshold, complete):
    """Packed RGB8 buffers, binary byte mask (0 or 255), caller-owned scope.

    Each selected pixel has an independently aligned unpainted backdrop.
    Threshold is an adopted ratio, not a universal accessibility policy.
    """
    unknown = {'verdict': 'UNKNOWN', 'samples': 0, 'minimum': None, 'worst': None}
    if (not isinstance(size, (tuple, list)) or len(size) != 2
            or not all(type(v) is int and v > 0 for v in size)
            or type(complete) is not bool or type(threshold) not in (int, Fraction)
            or not 1 <= threshold <= 21
            or any(type(v) is not bytes for v in (painted, backdrop, mask))):
        return unknown
    w, h = size
    if (len(mask) != w*h or len(painted) != 3*w*h or len(backdrop) != 3*w*h
            or not set(mask) <= {0, 255}):
        return unknown
    count, minimum, worst = 0, None, None
    for i, selected in enumerate(mask):
        if not selected:
            continue
        a = _luminance(painted[3*i:3*i+3])
        b = _luminance(backdrop[3*i:3*i+3])
        ratio = (max(a, b) + 0.05) / (min(a, b) + 0.05)
        count += 1
        if minimum is None or ratio < minimum:
            minimum, worst = ratio, (i % w, i // w)
    if minimum is None:
        return unknown
    close = math.isclose(minimum, float(threshold), rel_tol=1e-12, abs_tol=1e-12)
    verdict = ('UNKNOWN' if close else 'FAIL' if minimum < threshold else
               'PASS' if complete else 'UNKNOWN')
    return {'verdict': verdict, 'samples': count, 'minimum': minimum, 'worst': worst}


def assess_visibility(required, visibility, *, size, allowed_loss, complete):
    """Aligned required-ink mask and independently observed visibility.

    Required: 0 or 255. Visibility: 0=covered, 128=unresolved, 255=visible.
    Allowed loss is an explicitly adopted count, not a universal tolerance.
    Neither RGB equality nor bounding-box overlap proves coverage.
    """
    invalid = {'verdict': 'UNKNOWN', 'required': None, 'covered': None,
               'unresolved': None, 'first_covered': None}
    if (not isinstance(size, (tuple, list)) or len(size) != 2
            or not all(type(v) is int and v > 0 for v in size)
            or type(allowed_loss) is not int or allowed_loss < 0
            or type(complete) is not bool
            or type(required) is not bytes or type(visibility) is not bytes):
        return invalid
    w, h = size
    if (len(required) != w*h or len(visibility) != w*h
            or not set(required) <= {0, 255}
            or not set(visibility) <= {0, 128, 255}):
        return invalid
    count = required.count(255)
    if not count or allowed_loss >= count:
        return invalid
    covered = unresolved = 0
    first = None
    for i, (need, state) in enumerate(zip(required, visibility)):
        if not need:
            continue
        if state == 0:
            covered += 1
            if first is None:
                first = (i % w, i // w)
        elif state == 128:
            unresolved += 1
    verdict = ('FAIL' if covered > allowed_loss else
               'PASS' if complete and not unresolved else 'UNKNOWN')
    return {'verdict': verdict, 'required': count, 'covered': covered,
            'unresolved': unresolved, 'first_covered': first}


def measure_ink_region(mask, *, size, padding=0, proposed=None):
    """Measure an explicitly scoped binary ink mask in physical pixels.

    Optionally check whether a proposed half-open crop preserves all ink.
    No inference of ink identity, background or semantic regions.
    """
    unknown = {'verdict': 'UNKNOWN', 'bounds': None, 'ink_pixels': None,
               'lost_pixels': None}
    if (not isinstance(size, (tuple, list)) or len(size) != 2
            or not all(type(v) is int and v > 0 for v in size)
            or type(padding) is not int or padding < 0
            or type(mask) is not bytes):
        return unknown
    w, h = size
    if len(mask) != w*h or not set(mask) <= {0, 255}:
        return unknown
    if proposed is not None:
        if (not isinstance(proposed, (tuple, list)) or len(proposed) != 4
                or not all(type(v) is int for v in proposed)):
            return unknown
        x, y, a, b = proposed
        if not (0 <= x < x+a <= w and 0 <= y < y+b <= h):
            return unknown
    count = mask.count(255)
    if not count:
        return unknown
    top, bottom = mask.index(255) // w, mask.rindex(255) // w + 1
    left, right = w, 0
    for row in range(top, bottom):
        start, end = row*w, (row+1)*w
        first = mask.find(b'\xff', start, end)
        if first != -1:
            left = min(left, first-start)
            right = max(right, mask.rfind(b'\xff', start, end)-start+1)
    lost = 0
    if proposed is not None:
        lost = count - sum(mask.count(255, row*w+x, row*w+x+a)
                           for row in range(max(top, y), min(bottom, y+b)))
    left, top = max(0, left-padding), max(0, top-padding)
    right, bottom = min(w, right+padding), min(h, bottom+padding)
    return {'verdict': 'FAIL' if lost else 'PASS',
            'bounds': (left, top, right-left, bottom-top),
            'ink_pixels': count, 'lost_pixels': lost if proposed is not None else None}
