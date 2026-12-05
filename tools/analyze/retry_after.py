"""Interpret a supplied HTTP Retry-After field, without scheduling a retry."""
from datetime import datetime, timezone
from email.utils import parsedate_to_datetime, format_datetime
import re


def assess(fields, *, received_at, max_wait):
    """One field, UTC integer Unix receipt time, nonnegative integer wait budget.

    Accept delta-seconds and canonical IMF-fixdate only. Never truncate a delay
    to fit a budget; READY concerns timing only, not permission or replay safety.
    """
    def unknown(reason):
        return {'status': 'UNKNOWN', 'reason': reason}

    if (type(fields) is not list or len(fields) != 1 or type(fields[0]) is not str
            or len(fields[0]) > 128 or type(received_at) is not int
            or type(max_wait) is not int or max_wait < 0):
        return unknown('unsupported observation')
    value = fields[0].strip(' \t')
    if re.fullmatch(r'[0-9]{1,20}', value):
        delay = int(value)
    else:
        try:
            when = parsedate_to_datetime(value)
            if when.tzinfo != timezone.utc or format_datetime(when, usegmt=True) != value:
                return unknown('unsupported date format')
            epoch = datetime(1970, 1, 1, tzinfo=timezone.utc)
            offset = when - epoch
            delay = max(0, offset.days * 86400 + offset.seconds - received_at)
        except (ValueError, TypeError, OverflowError):
            return unknown('invalid date or delay')
    return {'status': 'BLOCKED' if delay > max_wait else 'READY' if delay == 0 else 'WAIT',
            'delay_seconds': delay, 'not_before': received_at + delay}
