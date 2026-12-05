#!/usr/bin/env python3
"""Check whether a trusted Claude stream-json trace is eligible for grading."""
import argparse
import json
from pathlib import Path

from evidence_json import MAX_BYTES, check_depth, finite_float, reject_constant, unique_object


def _eligible_events(trace, executor_exit):
    """Internal handoff: reason and physical-line events, only on eligibility."""
    if type(executor_exit) is not int or executor_exit != 0:
        return 'executor did not exit successfully', ()
    try:
        if len(trace) > MAX_BYTES:
            raise ValueError('size limit')
        events = []
        for number, line in enumerate(trace.decode('utf-8').split('\n'), 1):
            if not line.strip():
                continue
            event = json.loads(line, object_pairs_hook=unique_object,
                               parse_constant=reject_constant, parse_float=finite_float)
            check_depth(event)
            if not isinstance(event, dict):
                return 'invalid execution event', ()
            events.append((number, event))
    except (ValueError, RecursionError, OverflowError):
        return 'invalid execution JSON', ()
    turns = [event for _, event in events if event.get('type') in ('assistant', 'user', 'result')]
    if (not turns or turns[-1].get('type') != 'result' or
            turns[-1].get('subtype') != 'success' or turns[-1].get('is_error') is not False):
        return 'missing successful terminal result', ()
    if sum(event.get('type') == 'result' for event in turns) != 1:
        return 'multiple terminal results', ()
    denials = turns[-1].get('permission_denials', [])
    if not isinstance(denials, list):
        return 'invalid permission denials', ()
    if denials:
        return 'permission denied', ()
    pending, seen = set(), set()
    for event in turns[:-1]:
        message = event.get('message')
        if not isinstance(message, dict):
            return 'invalid message', ()
        content = message.get('content')
        if event['type'] == 'user' and isinstance(content, str):
            continue
        if not isinstance(content, list):
            return 'invalid message content', ()
        for block in content:
            if not isinstance(block, dict):
                return 'invalid message content', ()
            if event['type'] == 'assistant' and block.get('type') == 'tool_use':
                key = block.get('id')
                if not isinstance(key, str) or not key or key in seen:
                    return 'invalid tool call id', ()
                seen.add(key)
                pending.add(key)
            elif event['type'] == 'user' and block.get('type') == 'tool_result':
                key = block.get('tool_use_id')
                if not isinstance(key, str) or key not in pending:
                    return 'unmatched tool result', ()
                pending.remove(key)
    return ('missing tool result', ()) if pending else (None, events)


def check(trace, executor_exit):
    reason, _ = _eligible_events(trace, executor_exit)
    return reason


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('trace', type=Path)
    p.add_argument('--executor-exit', required=True, type=int)
    args = p.parse_args()
    try:
        with args.trace.open('rb') as stream:
            reason = check(stream.read(MAX_BYTES + 1), args.executor_exit)
    except OSError:
        reason = 'unable to read execution trace'
    result = {'decision': 'UNKNOWN' if reason else 'ELIGIBLE',
              'boundary': 'trace completeness only; not task success or authenticity'}
    if reason:
        result['reason'] = reason
    print(json.dumps(result))
    return 3 if reason else 0


if __name__ == '__main__':
    raise SystemExit(main())
