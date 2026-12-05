"""Media scoring: observed level decisions and static, explicit sound cues."""
from dataclasses import dataclass
from fractions import Fraction
from html.parser import HTMLParser
import math
import re

from sfx import relative_gain


@dataclass(frozen=True)
class Meter:
    integrated: float
    true_peak: float


def read_meter(stderr):
    """Read only the final FFmpeg ebur128 summary; no summary => unknown."""
    if not isinstance(stderr, str):
        raise ValueError("meter output must be text")
    marker = stderr.rfind("Summary:")
    if marker < 0:
        return None
    s = stderr[marker:]
    i = re.search(r"Integrated loudness:\s*I:\s*(-inf|[+-]?\d+(?:\.\d+)?)\s*LUFS", s)
    p = re.search(r"True peak:\s*Peak:\s*(-inf|[+-]?\d+(?:\.\d+)?)\s*dBFS", s)
    return Meter(float(i[1]), float(p[1])) if i and p else None


def _finite(x):
    if isinstance(x, bool) or not isinstance(x, (int, float)) or not math.isfinite(x):
        raise ValueError("finite number required")
    return float(x)


def delivery_verdict(meter, *, target, tolerance, ceiling, actual_samples,
                     expected_samples, sample_tolerance=0):
    """Only an observed final encode may be supplied as delivery evidence."""
    target, tolerance, ceiling = map(_finite, (target, tolerance, ceiling))
    if tolerance < 0 or ceiling > 0:
        raise ValueError("invalid limits")
    for n in (expected_samples, sample_tolerance):
        if type(n) is not int or n < 0:
            raise ValueError("invalid sample count")
    if expected_samples == 0:
        raise ValueError("empty expected output")
    fail, unknown = [], []
    if meter is None:
        unknown.append("loudness or true peak unobserved")
    else:
        for name, value in (("integrated", meter.integrated), ("true peak", meter.true_peak)):
            if value == -math.inf:
                fail.append(name + " silent")
            else:
                _finite(value)
        if not target - tolerance <= meter.integrated <= target + tolerance:
            fail.append("integrated loudness")
        if meter.true_peak > ceiling:
            fail.append("true peak")
    if actual_samples is None:
        unknown.append("decoded sample count unobserved")
    elif type(actual_samples) is not int or actual_samples < 0:
        raise ValueError("invalid observed sample count")
    elif abs(actual_samples - expected_samples) > sample_tolerance:
        fail.append("duration")
    return {"verdict": "FAIL" if fail else "UNKNOWN" if unknown else "PASS",
            "failures": fail, "unknowns": unknown}


def recovery_filter(meter, *, target, ceiling, max_boost_db, sample_rate=48000,
                    trigger_db=0.5):
    """Optional correction after two-pass loudnorm. Return a filter, not a PASS.

    Use only on approved PCM; remeasure decoded delivery, including duration.
    """
    target, ceiling, trigger = map(_finite, (target, ceiling, trigger_db))
    cap = _finite(max_boost_db)
    if ceiling >= 0 or trigger < 0 or cap < 0 or type(sample_rate) is not int or not 8000 <= sample_rate <= 96000:
        raise ValueError("invalid recovery policy")
    if meter is None or meter.integrated == -math.inf or meter.true_peak == -math.inf:
        return None
    peak = _finite(meter.true_peak)
    gain = relative_gain(target, meter.integrated, 0, max_boost_db=cap, as_db=True)
    if gain is None:
        return None
    if abs(gain) <= trigger and peak <= ceiling:
        return "anull"
    limit = 10 ** (ceiling / 20)
    if not 0.0625 <= limit <= 1:
        raise ValueError("limiter ceiling outside provider range")
    return (f"volume={gain:.8f}dB,aresample={sample_rate * 4},"
            f"alimiter=limit={limit:.9f}:level=false:latency=true,"
            f"aresample={sample_rate}")


@dataclass(frozen=True)
class Cue:
    identity: str
    intent: str
    start: Fraction
    end: Fraction


class _CueParser(HTMLParser):
    def __init__(self, duration):
        super().__init__(convert_charrefs=True)
        self.duration = duration
        self.cues = []
        self.errors = []
        self.seen = set()
        self.ignored = []

    def handle_starttag(self, tag, attrs):
        if tag in ("script", "style", "template"):
            self.ignored.append(tag)
            return
        if self.ignored:
            return
        data = dict(attrs)
        names = ("data-sfx-intent", "data-sfx-start", "data-sfx-dur")
        if not any(n in data for n in names):
            return
        line = self.getpos()[0]
        try:
            if any(sum(k == n for k, _ in attrs) != 1 for n in (*names, "id")):
                raise ValueError("explicit unique id, intent, start and duration required")
            identity, intent = data["id"], data[names[0]]
            if not identity or not intent or not identity.strip() or not intent.strip() or identity in self.seen:
                raise ValueError("invalid or duplicate cue identity")
            self.seen.add(identity)
            start, duration = Fraction(data[names[1]]), Fraction(data[names[2]])
            if start < 0 or duration <= 0 or start + duration > self.duration:
                raise ValueError("cue outside output clock")
            self.cues.append(Cue(identity, intent, start, start + duration))
        except (ValueError, TypeError, ZeroDivisionError) as e:
            self.errors.append((line, str(e)))

    def handle_endtag(self, tag):
        if self.ignored and self.ignored[-1] == tag:
            self.ignored.pop()


def extract_cues(html, duration):
    """Static single-composition cue annotations, never execute HTML.

    Times are already absolute output times; nested offsets/DOM visibility need
    separate evidence. Missing/duplicate/invalid rows withhold completion.
    """
    if not isinstance(html, str) or isinstance(duration, bool) or not isinstance(duration, (int, str, Fraction)):
        raise ValueError("explicit HTML and exact duration required")
    end = Fraction(duration)
    if end <= 0:
        raise ValueError("invalid output extent")
    parser = _CueParser(end)
    parser.feed(html)
    parser.close()
    return {"verdict": "FAIL" if parser.errors else "PASS",
            "cues": tuple(sorted(parser.cues, key=lambda cue: cue.start)),
            "errors": tuple(parser.errors)}
