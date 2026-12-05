"""Exact sample-clock sound edit planning; no synthesis, mixing or I/O."""
from dataclasses import dataclass
from fractions import Fraction
import math


def _integer(x):
    if type(x) is not int:
        raise ValueError("integer sample coordinate required")
    return x


def contact_start(target, onset, asset_samples, output_samples):
    """Place the measured asset contact on target; never silently trim handles."""
    target, asset_samples, output_samples = map(_integer, (target, asset_samples, output_samples))
    if asset_samples <= 0 or output_samples <= 0 or not 0 <= target < output_samples:
        raise ValueError("invalid extent")
    if onset is None:
        return {"verdict": "UNKNOWN", "start": None}
    onset = _integer(onset)
    if not 0 <= onset < asset_samples:
        raise ValueError("invalid asset contact")
    start = target - onset
    if start < 0 or start + asset_samples > output_samples:
        return {"verdict": "FAIL", "start": None}
    return {"verdict": "PASS", "start": start}


@dataclass(frozen=True)
class Duck:
    start: int
    end: int
    depth_db: float
    attack: int
    release: int

    def __post_init__(self):
        for v in (self.start, self.end, self.attack, self.release):
            _integer(v)
        if (not 0 <= self.start < self.end or min(self.attack, self.release) < 0
                or isinstance(self.depth_db, bool)
                or not math.isfinite(self.depth_db) or not 0 <= self.depth_db <= 120):
            raise ValueError("invalid duck window")

    def reduction(self, sample):
        if self.start <= sample < self.end:
            return self.depth_db
        if self.attack and self.start - self.attack <= sample < self.start:
            return self.depth_db * (sample - self.start + self.attack) / self.attack
        if self.release and self.end <= sample < self.end + self.release:
            return self.depth_db * (self.end + self.release - sample) / self.release
        return 0.0


def bed_gain(sample, windows):
    """Absolute gain at a sample. Strongest concurrent reduction wins; no stacking."""
    if _integer(sample) < 0:
        raise ValueError("negative output sample")
    return 10 ** (-max((w.reduction(sample) for w in windows), default=0.0) / 20)


def cue_ducks(cues, rate, output_samples, policies):
    """Accepted (intent,start,end) samples -> independent bed attenuation windows.

    Caller supplies intent -> (mode, lead_seconds, depth_dB, attack_seconds,
    release_seconds). Exact sample conversion; no defaults or provider calls.
    Unmapped cues are returned explicitly, not silently classified.
    """
    rate, output_samples = map(_integer, (rate, output_samples))
    if min(rate, output_samples) <= 0:
        raise ValueError("invalid output clock")

    def count(v):
        if isinstance(v, bool) or not isinstance(v, (int, str, Fraction)):
            raise ValueError("exact seconds required")
        n = Fraction(v) * rate
        if n < 0 or n.denominator != 1:
            raise ValueError("off-grid seconds")
        return int(n)

    windows, unresolved = [], []
    for intent, start, end in cues:
        start, end = map(_integer, (start, end))
        if not isinstance(intent, str) or not intent or not 0 <= start < end <= output_samples:
            raise ValueError("invalid cue")
        if intent not in policies:
            unresolved.append((intent, start, end))
            continue
        mode, lead, depth, attack, release = policies[intent]
        lead, attack, release = map(count, (lead, attack, release))
        if mode not in ("before", "under"):
            raise ValueError("unknown duck mode")
        a, b = max(0, start - lead), start if mode == "before" else end
        if a < b:
            windows.append(Duck(a, b, depth, attack, release))
    return tuple(windows), tuple(unresolved)

def apply_ducks(pcm, windows):
    """Apply approved windows to a single normalized PCM channel; no limiter."""
    if not isinstance(pcm, (list, tuple)) or not pcm:
        raise ValueError("nonempty PCM channel required")
    if any(isinstance(x, bool) or not isinstance(x, (float, int))
           or not math.isfinite(x) or abs(x) > 1 for x in pcm):
        raise ValueError("normalized finite PCM required")
    if not isinstance(windows, tuple) or any(not isinstance(w, Duck) for w in windows):
        raise ValueError("accepted immutable duck windows required")
    if any(w.end > len(pcm) for w in windows):
        raise ValueError("duck exceeds output extent")
    return tuple(x * bed_gain(n, windows) for n, x in enumerate(pcm))


def automate_bed(pcm, cues, rate, policies):
    """Molecule: accepted cue windows -> immutable windows -> attenuated PCM.
    
    Missing intent mapping prevents the transform; resolve or intentionally
    exclude it before retrying. No IO, mixing, limiting or provider calls.
    """
    if not isinstance(pcm, (list, tuple)) or not pcm:
        raise ValueError("nonempty PCM channel required")
    windows, unresolved = cue_ducks(cues, rate, len(pcm), policies)
    if unresolved:
        return {"verdict": "UNKNOWN", "windows": windows,
                "unresolved": unresolved, "pcm": None}
    return {"verdict": "PASS", "windows": windows,
            "unresolved": (), "pcm": apply_ducks(pcm, windows)}
