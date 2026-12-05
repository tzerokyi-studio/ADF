"""Check declared result-before-invocation obligations on an eligible trace."""
from hashlib import sha256

from execution_trace import _eligible_events


def evaluate(trace, executor_exit, edges, matches, classification_ref, *, text_matches=None):
    """Return parity-compatible gate observations, not semantic classifications.

    edges: {gate: (earlier_phase, later_phase)}; both phases must occur.
    matches: {phase: [tool call IDs]}; exhaustive labels for this scoped phase.
    Missing/None is unknown, [] is reviewed absence. Each call has one label.
    Optional text_matches maps distinct phase names to reviewed assistant text
    block positions (one-based line, zero-based content index). These are
    observations of trace messages, not external delivery or semantic grading.
    The caller binds labels and rubric to the exact trace and evidence receipt.
    """
    if (type(trace) is not bytes or not isinstance(edges, dict) or not edges
            or not isinstance(matches, dict) or not isinstance(classification_ref, str)
            or not classification_ref.strip()):
        raise ValueError('invalid order contract')
    def name(v):
        return isinstance(v, str) and bool(v.strip())
    if any(not name(gate) or not isinstance(pair, (tuple, list)) or len(pair) != 2
           or not all(name(v) for v in pair) or pair[0] == pair[1]
           for gate, pair in edges.items()):
        raise ValueError('invalid ordering edge')
    if text_matches is None:
        text_matches = {}
    if not isinstance(text_matches, dict) or matches.keys() & text_matches.keys():
        raise ValueError('invalid or overlapping text phase labels')
    reason, events = _eligible_events(trace, executor_exit)
    if reason:
        return [dict(gate=g, verdict='UNKNOWN', sources=[], reason=reason) for g in edges]
    starts, ends = {}, {}
    for i, event in events:
        kind = event.get('type')
        if kind not in ('assistant', 'user'):
            continue
        blocks = event['message']['content']
        if isinstance(blocks, str):
            continue
        for index, block in enumerate(blocks):
            if kind == 'assistant' and block.get('type') == 'tool_use':
                starts[block['id']] = i
            elif kind == 'user' and block.get('type') == 'tool_result':
                ends[block['tool_use_id']] = i
            elif (kind == 'assistant' and block.get('type') == 'text'
                  and name(block.get('text'))):
                starts[(i, index)] = ends[(i, index)] = i
    assigned = set()
    for phase, ids in matches.items():
        if not name(phase) or (ids is not None and not isinstance(ids, list)):
            raise ValueError('invalid phase labels')
        for key in ids or []:
            if not name(key) or key not in starts or key in assigned:
                raise ValueError('unknown or multiply assigned call ID')
            assigned.add(key)
    phases = dict(matches)
    for phase, positions in text_matches.items():
        if not name(phase) or (positions is not None and not isinstance(positions, list)):
            raise ValueError('invalid text phase labels')
        keys = None if positions is None else []
        for pos in positions or []:
            if (not isinstance(pos, (tuple, list)) or len(pos) != 2
                    or any(type(v) is not int for v in pos)):
                raise ValueError('invalid text block position')
            key = tuple(pos)
            if key not in starts or key in assigned:
                raise ValueError('unknown or multiply assigned assistant text block')
            assigned.add(key)
            keys.append(key)
        phases[phase] = keys
    digest = 'sha256:' + sha256(trace).hexdigest()
    rows = []
    for gate, (a, b) in edges.items():
        first, second = phases.get(a), phases.get(b)
        sources = [digest, classification_ref]
        if first == [] or second == []:
            verdict, reason = 'FAIL', 'required phase absent in reviewed classification'
        elif first is None or second is None:
            verdict, reason = 'UNKNOWN', 'unresolved classification'
        else:
            end, start = max(ends[k] for k in first), min(starts[k] for k in second)
            sources.extend([f'{digest}#L{end}', f'{digest}#L{start}'])
            verdict = 'PASS' if end < start else 'FAIL'
            if a in text_matches or b in text_matches:
                reason = ('observed prerequisite precedes later phase' if end < start
                          else 'required phase order not established')
            else:
                reason = 'observed return precedes later invocation' if end < start else 'later invocation preceded prerequisite return'
        rows.append(dict(gate=gate, verdict=verdict, sources=sources, reason=reason))
    return rows
