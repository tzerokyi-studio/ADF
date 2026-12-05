"""Frame-grid diagnostic for observed complete, unobscured reading windows.
No OCR, renderer, approval or universal reading-speed policy.
"""
from dataclasses import dataclass
from fractions import Fraction
import unicodedata


@dataclass(frozen=True)
class ReadingPolicy:
    latin_cps: Fraction
    cjk_cps: Fraction
    padding: Fraction
    minimum: Fraction

    def __post_init__(self):
        if min(self.latin_cps, self.cjk_cps) <= 0 or min(self.padding, self.minimum) < 0:
            raise ValueError("invalid reading policy")


def required_seconds(text, policy):
    if not isinstance(text, str) or not text.strip():
        raise ValueError("reading text must be nonempty")
    cjk = other = 0
    for char in unicodedata.normalize("NFC", text):
        if char.isspace() or unicodedata.category(char).startswith("M"):
            continue
        cp = ord(char)
        if (0x3400 <= cp <= 0x9FFF or 0x20000 <= cp <= 0x323AF
                or 0x3040 <= cp <= 0x30FF or 0xAC00 <= cp <= 0xD7AF
                or 0x1100 <= cp <= 0x11FF or 0x3130 <= cp <= 0x318F):
            cjk += 1
        else:
            other += 1
    return max(policy.minimum, policy.padding + Fraction(cjk)/policy.cjk_cps
               + Fraction(other)/policy.latin_cps)


def reading_windows(fps, frames, expected, observations, policy):
    """Expected: {id: full_text}; observations: iterable per frame of IDs
    proven fully revealed, legible and unoccluded. None = missing observation.
    Repeated appearances do not accumulate into a contiguous window.
    Returns per-ID evidence; empty expected is explicitly NOT_APPLICABLE.
    Caller establishes actual visual evidence, not just declared DOM boxes.
    """
    fps = Fraction(fps)
    if fps <= 0 or type(frames) is not int or frames <= 0:
        raise ValueError("invalid clock")
    if not isinstance(expected, dict) or any(not isinstance(k, str) or not k for k in expected):
        raise ValueError("invalid expected IDs")
    needed = {k: required_seconds(v, policy) for k, v in expected.items()}
    if not needed:
        return {"status": "NOT_APPLICABLE", "items": {}}
    current = dict.fromkeys(needed, 0)
    best = current.copy()
    missing = False
    count = 0
    for visible in observations:
        count += 1
        if count > frames:
            raise ValueError("extra frame")
        if visible is None:
            missing = True
            visible = ()
        if isinstance(visible, str):
            raise ValueError("expected a collection of IDs")
        ids = set(visible)
        if not ids <= needed.keys():
            raise ValueError("unknown text ID")
        for k in needed:
            current[k] = current[k]+1 if k in ids else 0
            best[k] = max(best[k], current[k])
    missing |= count != frames
    items = {}
    for k in needed:
        seconds = Fraction(best[k], 1)/fps
        status = "UNKNOWN" if missing else ("PASS" if seconds >= needed[k] else "FAIL")
        items[k] = {"status": status, "longest_frames": best[k],
                    "seconds": str(seconds), "required_seconds": str(needed[k])}
    status = "UNKNOWN" if missing else ("PASS" if all(v["status"] == "PASS" for v in items.values()) else "FAIL")
    return {"status": status, "items": items}
