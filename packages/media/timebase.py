"""Exact, bounded ripple-cut planning. No media IO or render authority."""
import re
from dataclasses import dataclass
from fractions import Fraction


@dataclass(frozen=True, slots=True)
class KeepSegment:
    source_frames: tuple[int, int]
    source_samples: tuple[int, int]
    output_frames: tuple[int, int]
    output_samples: tuple[int, int]


@dataclass(frozen=True, slots=True)
class KeepPlan:
    fps: Fraction
    sample_rate: int
    frames: int
    samples: int
    segments: tuple[KeepSegment, ...]


def keep_plan(rate, sample_rate, frames, keep):
    if not isinstance(rate, str) or not re.fullmatch(r'[1-9][0-9]*(/[1-9][0-9]*)?', rate):
        raise ValueError('rate must be exact positive integer or ratio')
    fps = Fraction(rate)
    if not 0 < fps <= 1000:
        raise ValueError('unsupported frame rate')
    if type(sample_rate) is not int or sample_rate <= 0 or type(frames) is not int or frames <= 0:
        raise ValueError('positive integer sample rate and observed frame count required')
    if not isinstance(keep, list) or not keep:
        raise ValueError('nonempty keep intervals required')
    def sample(frame):
        value = frame * sample_rate / fps
        if value.denominator != 1:
            raise ValueError('fractional sample boundary: rounding policy required')
        return value.numerator
    result, cursor, previous = [], 0, 0
    for span in keep:
        if (not isinstance(span, list) or len(span) != 2 or
                any(type(x) is not int for x in span)):
            raise ValueError('integer half-open intervals required')
        start, end = span
        if not previous <= start < end <= frames:
            raise ValueError('intervals must be ordered, disjoint and in bounds')
        stop = cursor + end - start
        result.append(KeepSegment((start, end), (sample(start), sample(end)),
                                  (cursor, stop), (sample(cursor), sample(stop))))
        cursor, previous = stop, end
    return KeepPlan(fps, sample_rate, cursor, sample(cursor), tuple(result))
