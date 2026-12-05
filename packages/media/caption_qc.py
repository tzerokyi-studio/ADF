"""Caption readability on accepted parsed cues, not a format parser."""
from fractions import Fraction
import unicodedata


def check_cues(cues, *, duration_ms, overlap, max_lines, max_chars, max_cps):
    """Rows: (id, start_ms, end_ms, visible lines).

    Caller resolves SRT/VTT syntax and markup via the selected provider. Counts
    NFC Unicode code points (not graphemes or rendered width). None is UNKNOWN.
    All limits and overlap policy are explicit delivery choices.
    """
    if (any(type(n) is not int or n <= 0 for n in (duration_ms, max_lines, max_chars))
            or overlap not in ("allow", "reject")
            or isinstance(max_cps, bool) or not isinstance(max_cps, (str, int, Fraction))):
        raise ValueError("invalid policy")
    cps = Fraction(max_cps)
    if cps <= 0:
        raise ValueError("invalid reading limit")
    failures, warnings, unknowns, seen = [], [], [], set()
    previous_start, furthest_end = -1, -1
    for key, start, end, lines in cues:
        if not isinstance(key, str) or not key or key in seen:
            raise ValueError("unique cue identity required")
        seen.add(key)
        if start is None or end is None:
            unknowns.append((key, "timing"))
            valid = False
        else:
            if type(start) is not int or type(end) is not int:
                raise ValueError("integer milliseconds required")
            valid = 0 <= start < end <= duration_ms
            if not valid:
                failures.append((key, "extent"))
            else:
                if start < previous_start:
                    failures.append((key, "order"))
                if overlap == "reject" and start < furthest_end:
                    failures.append((key, "overlap"))
                previous_start = start
                furthest_end = max(furthest_end, end)
        if lines is None:
            unknowns.append((key, "visible_text"))
            continue
        if not isinstance(lines, (tuple, list)) or any(not isinstance(s, str) for s in lines):
            raise ValueError("visible lines required")
        counts = [len(unicodedata.normalize("NFC", s).strip()) for s in lines]
        if not any(counts):
            failures.append((key, "empty"))
        if len(lines) > max_lines:
            warnings.append((key, "lines"))
        if any(n > max_chars for n in counts):
            warnings.append((key, "characters"))
        if valid and sum(counts) * 1000 > cps * (end - start):
            warnings.append((key, "reading_rate"))
    if not seen:
        unknowns.append(("", "no_cues"))
    return {"verdict": "FAIL" if failures else "UNKNOWN" if unknowns else "PASS",
            "failures": failures, "warnings": warnings, "unknowns": unknowns}
