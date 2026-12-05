"""Candidate graphic timing guard on accepted output-clock observations."""
from fractions import Fraction

TUTORIAL_PROFILE = {"early": "0.5", "empty": "1", "anchor": "0.6"}


def _time(value):
    if isinstance(value, bool) or not isinstance(value, (str, int, Fraction)):
        raise ValueError("exact time required")
    t = Fraction(value)
    if t < 0:
        raise ValueError("negative time")
    return t


def graphic_timing(start, end, word_at, entries, *, limits):
    """Entries: id, first visible time (or None), accepted spoken anchor (or None).

    All times refer to the same output clock. Missing evidence is UNKNOWN;
    a known violation is FAIL even if another entry is unknown.
    """
    early, empty, anchor = (_time(limits[k]) for k in ("early", "empty", "anchor"))
    start, end = _time(start), _time(end)
    if end <= start:
        raise ValueError("empty graphic interval")
    failures, unknowns, visible, seen = [], [], [], set()
    if word_at is None:
        unknowns.append("graphic anchor missing")
    else:
        w = _time(word_at)
        if w - start > early or start - w > anchor:
            failures.append("graphic entrance outside anchor window")
    for label, at, word in entries:
        if not isinstance(label, str) or not label.strip() or label in seen:
            raise ValueError("entry identity required and unique")
        seen.add(label)
        if at is None or word is None:
            unknowns.append(label + ": missing visibility or anchor")
        if at is None:
            continue
        at = _time(at)
        if not start <= at < end:
            failures.append(label + ": outside graphic interval")
        else:
            visible.append(at)
        if word is not None and abs(at - _time(word)) > anchor:
            failures.append(label + ": reveal outside anchor window")
    if not seen:
        failures.append("graphic has no declared content")
    elif len(visible) == len(seen) and min(visible) - start > empty:
        failures.append("graphic empty too long")
    verdict = "FAIL" if failures else "UNKNOWN" if unknowns else "PASS"
    return {"verdict": verdict, "failures": failures, "unknowns": unknowns}
