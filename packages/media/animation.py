"""Exact random-access sampling of a finite, zero-origin animation."""
from bisect import bisect_right
from dataclasses import dataclass
from fractions import Fraction


@dataclass(frozen=True, slots=True)
class AnimationClock:
    ends: tuple[Fraction, ...]

    @classmethod
    def from_durations(cls, durations):
        ends = []
        total = Fraction(0)
        for duration in durations:
            if not isinstance(duration, (int, str, Fraction)) or isinstance(duration, bool):
                raise ValueError('exact duration required')
            step = Fraction(duration)
            if step <= 0:
                raise ValueError('positive duration required')
            total += step
            ends.append(total)
        if not ends:
            raise ValueError('empty animation')
        return cls(tuple(ends))

    def sample(self, frame, fps, speed=Fraction(1), end='loop'):
        """Return source index, exact local source time and loop number, or None for clear."""
        if type(frame) is not int or frame < 0:
            raise ValueError('nonnegative output frame required')
        if any(not isinstance(x, (int, str, Fraction)) or isinstance(x, bool) for x in (fps, speed)):
            raise ValueError('exact rate required')
        fps, speed = Fraction(fps), Fraction(speed)
        if fps <= 0 or speed <= 0 or end not in ('loop', 'hold', 'clear'):
            raise ValueError('positive rate and supported end policy required')
        t = frame * speed / fps
        if t >= self.ends[-1]:
            if end == 'clear':
                return None
            if end == 'hold':
                return len(self.ends)-1, self.ends[-1], 0
        cycle, local = divmod(t, self.ends[-1])
        return bisect_right(self.ends, local), local, cycle
