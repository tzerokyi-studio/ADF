"""Derive an explicitly selected palette; nominal contrast is not rendered proof."""
import re
from fractions import Fraction
from packages.tzaim.verify.pixel_contrast import assess

ROLES = ('background', 'foreground', 'card', 'card_foreground',
         'muted', 'muted_foreground', 'border')
PAIRS = (('primary', 'on_primary'), ('secondary', 'on_secondary'),
         ('accent', 'on_accent'), ('background', 'foreground'),
         ('card', 'card_foreground'), ('muted', 'muted_foreground'),
         ('destructive', 'on_destructive'))


def _rgb(color):
    if not isinstance(color, str) or not re.fullmatch(r'#[0-9a-fA-F]{6}', color):
        return None
    return bytes.fromhex(color[1:])


def _check(a, b, threshold):
    x, y = _rgb(a), _rgb(b)
    if x is None or y is None:
        return {'verdict': 'UNKNOWN', 'ratio': None}
    result = assess(x, y, bytes([255]), size=(1, 1),
                    threshold=threshold, complete=True)
    return {'verdict': result['verdict'], 'ratio': result['minimum']}


def derive(palette, surfaces, *, fallback_ring=None,
           text_threshold=Fraction(9, 2), ring_threshold=3):
    """Pure proposal: preserve brand roles, replace explicit surface roles.

    Thresholds are caller policy. Unsupported/alpha colors are UNKNOWN.
    The ring check is against background only, not a focus criterion proof.
    No fallback palette or owner token write.
    """
    if (not isinstance(palette, dict) or not isinstance(surfaces, dict)
            or set(surfaces) != set(ROLES)
            or any(_rgb(v) is None for v in surfaces.values())
            or any(type(v) not in (int, Fraction) or not 1 <= v <= 21
                   for v in (text_threshold, ring_threshold))
            or (fallback_ring is not None and _rgb(fallback_ring) is None)):
        raise ValueError('explicit opaque surface roles and valid thresholds required')
    result = dict(palette)
    result.update(surfaces)
    ring = None
    for color in (palette.get('ring'), palette.get('accent'),
                  palette.get('primary'), fallback_ring):
        if _check(color, result['background'], ring_threshold)['verdict'] == 'PASS':
            ring = color
            break
    if ring is None:
        result.pop('ring', None)
    else:
        result['ring'] = ring
    checks = {a + '/' + b: _check(result.get(a), result.get(b), text_threshold)
              for a, b in PAIRS}
    checks['ring/background'] = _check(ring, result['background'], ring_threshold)
    return {'palette': result, 'checks': checks, 'changed_roles': sorted(
        k for k in set(palette) | set(result) if palette.get(k) != result.get(k)),
        'scope': 'nominal opaque colors only; rendered accessibility not established'}
