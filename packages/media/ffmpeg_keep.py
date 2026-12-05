"""Compile a trusted KeepPlan to a local FFmpeg filter graph; no execution."""
from timebase import KeepPlan


def keep_filters(plan: KeepPlan) -> str:
    """First input, one selected video/audio stream, aligned CFR clocks.

    Graph output labels are [v] and [a]. The caller owns mapping these labels,
    codecs, paths, authority, execution and independent output verification.
    """
    count = len(plan.segments)
    parts = []
    if count > 1:
        for kind in ('v', 'a'):
            split = 'split' if kind == 'v' else 'asplit'
            parts.append(f'[0:{kind}:0]{split}={count}' + ''.join(f'[{kind}{i}]' for i in range(count)))
    for i, seg in enumerate(plan.segments):
        s, e = seg.source_frames
        a, b = seg.source_samples
        v_in, a_in = (f'v{i}', f'a{i}') if count > 1 else ('0:v:0', '0:a:0')
        v_out, a_out = (f'x{i}', f'y{i}') if count > 1 else ('v', 'a')
        parts += [f'[{v_in}]trim=start_frame={s}:end_frame={e},setpts=PTS-STARTPTS[{v_out}]',
                  f'[{a_in}]atrim=start_sample={a}:end_sample={b},asetpts=N/SR/TB[{a_out}]']
    if count > 1:
        parts.append(''.join(f'[x{i}][y{i}]' for i in range(count)) + f'concat=n={count}:v=1:a=1[v][a]')
    return ';'.join(parts)
