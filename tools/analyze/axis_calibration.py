"""Calibrate an independently established axis-aligned positive mapping."""
from dataclasses import dataclass
from fractions import Fraction


def scalar(value):
    if type(value) not in (int, Fraction):
        raise ValueError('exact integer or Fraction required')
    return Fraction(value)


def point(value):
    if not isinstance(value, (tuple, list)) or len(value) != 2:
        raise ValueError('two coordinates required')
    return tuple(map(scalar, value))


@dataclass(frozen=True)
class AxisCalibration:
    frame: str
    scale: tuple
    origin: tuple

    def document_point(self, screen, *, frame):
        if frame != self.frame:
            raise ValueError('geometry identity changed')
        return tuple((v-o)/s for v,o,s in zip(point(screen), self.origin, self.scale))


def calibrate(frame, first, second, check, tolerance):
    """Each anchor is (document point, screen point); check is independent."""
    if not isinstance(frame, str) or not frame.strip():
        raise ValueError('geometry identity required')
    d1, s1 = map(point, first)
    d2, s2 = map(point, second)
    dc, sc = map(point, check)
    tol = point(tolerance)
    if any(t < 0 for t in tol) or dc in (d1, d2):
        raise ValueError('independent check and nonnegative tolerance required')
    if any(a == b for a,b in zip(d1,d2)):
        raise ValueError('degenerate calibration axis')
    scale = tuple((b-a)/(y-x) for a,b,x,y in zip(s1,s2,d1,d2))
    if any(s <= 0 for s in scale):
        raise ValueError('nonpositive scale')
    origin = tuple(a-s*x for a,s,x in zip(s1,scale,d1))
    if any(abs(o+s*x-y)>t for o,s,x,y,t in zip(origin,scale,dc,sc,tol)):
        raise ValueError('independent check outside tolerance')
    return AxisCalibration(frame, scale, origin)
