"""Resolve a naive local wall time without silently selecting a DST fold."""
from datetime import datetime, timezone
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError


def resolve(local, zone):
    """Return distinct UTC instants, or UNKNOWN for unsupported input/tzdata."""
    if (type(local) is not datetime or local.tzinfo is not None
            or local.fold != 0 or not isinstance(zone, str) or not zone):
        return {'state': 'UNKNOWN', 'utc': ()}
    try:
        tz = ZoneInfo(zone)
        candidates = set()
        for fold in (0, 1):
            utc = local.replace(tzinfo=tz, fold=fold).astimezone(timezone.utc)
            if utc.astimezone(tz).replace(tzinfo=None) == local:
                candidates.add(utc)
    except (ValueError, OverflowError, ZoneInfoNotFoundError, OSError):
        return {'state': 'UNKNOWN', 'utc': ()}
    instants = tuple(sorted(candidates))
    return {'state': ('GAP', 'UNIQUE', 'AMBIGUOUS')[len(instants)], 'utc': instants}
