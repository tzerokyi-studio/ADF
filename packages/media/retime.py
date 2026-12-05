"""Project exact timed intervals through an already accepted keep-plan."""
from fractions import Fraction
from timebase import KeepPlan


def project_interval(plan: KeepPlan, start, end):
    """Return (source start/end, output start/end) in exact seconds.

    The plan is the trusted output of keep_plan, not arbitrary serialized input.
    Preserve separate pieces across removed spans; do not rewrite cue content.
    """
    if not isinstance(start, (str, int, Fraction)) or isinstance(start, bool) or not isinstance(end, (str, int, Fraction)) or isinstance(end, bool):
        raise ValueError('exact time required')
    lo, hi = Fraction(start), Fraction(end)
    fps = plan.fps
    if not 0 <= lo < hi:
        raise ValueError('nonempty nonnegative interval required')
    pieces = []
    for seg in plan.segments:
        s, e = (Fraction(f) / fps for f in seg.source_frames)
        out = Fraction(seg.output_frames[0]) / fps
        a, b = max(lo, s), min(hi, e)
        if a < b:
            pieces.append((a, b, out + a - s, out + b - s))
    return pieces
