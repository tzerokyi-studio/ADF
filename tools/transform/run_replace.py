"""Replace literal markers across ordered text runs without merging runs."""
import re


def replace(runs, values):
    """Markers are {{identifier}}; replacement text belongs to opening run.

    Caller supplies one plain-text logical container and authorizes the
    opening run's style for each replacement. Return same number of runs.
    No recursive expansion, file I/O, or format-specific mutation.
    """
    if (not isinstance(runs, (list, tuple)) or not all(type(r) is str for r in runs)
            or not isinstance(values, dict) or not all(
                type(k) is str and re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]*', k)
                and type(v) is str for k, v in values.items())):
        raise ValueError('unsupported input')
    source = ''.join(runs)
    pattern = re.compile(r'\{\{([A-Za-z_][A-Za-z0-9_]*)\}\}')
    matches = list(pattern.finditer(source))
    cursor = 0
    for m in matches:
        if any(x in source[cursor:m.start()] for x in ('{{', '}}')):
            raise ValueError('malformed marker')
        cursor = m.end()
    if any(x in source[cursor:] for x in ('{{', '}}')):
        raise ValueError('malformed marker')
    if {m.group(1) for m in matches} != values.keys():
        raise ValueError('marker/value mismatch')
    from bisect import bisect_right
    from itertools import accumulate
    ends = list(accumulate(map(len, runs)))
    starts = [0] + ends[:-1]
    out = list(runs)
    for m in reversed(matches):
        a, b = m.span()
        first, last = bisect_right(ends, a), bisect_right(ends, b-1)
        left, right = a-starts[first], b-starts[last]
        value = values[m.group(1)]
        if first == last:
            out[first] = out[first][:left] + value + out[first][right:]
        else:
            out[first] = out[first][:left] + value
            for i in range(first+1, last):
                out[i] = ''
            out[last] = out[last][right:]
    return tuple(out)
