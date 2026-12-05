"""Opt-in cache for deterministic byte transforms, not verification receipts."""
import hashlib
import json
import re
import sqlite3
from pathlib import Path


def digest(data):
    return hashlib.sha256(data).hexdigest()


def cache_key(source, transform_id, config):
    if type(source) is not bytes or type(config) is not bytes:
        raise TypeError('immutable source and config bytes required')
    if not isinstance(transform_id, str) or not transform_id.strip():
        raise ValueError('explicit transform identity required')
    return digest(b'adf/content-cache@1\0' + bytes.fromhex(digest(source))
                  + bytes.fromhex(digest(transform_id.encode('utf-8')))
                  + bytes.fromhex(digest(config)))


def cached_bytes(store, source, transform_id, config, transform, *, enabled=True):
    """Return (result bytes, hit). Caller owns trusted storage and purity scope.

    The transform must depend only on source, config and the declared version.
    No freshness, authority, authenticity or verification verdict is implied.
    """
    key = cache_key(source, transform_id, config)

    def compute():
        result = transform(source, config)
        if type(result) is not bytes:
            raise TypeError('transform must return bytes')
        return result

    if not enabled:
        return compute(), False
    path = Path(store)
    db = sqlite3.connect(path, timeout=5)
    try:
        with db:
            db.execute('CREATE TABLE IF NOT EXISTS results (key TEXT PRIMARY KEY, value BLOB NOT NULL, sha TEXT NOT NULL)')
            row = db.execute('SELECT value, sha FROM results WHERE key=?', (key,)).fetchone()
            if row is not None and type(row[0]) is bytes and digest(row[0]) == row[1]:
                return row[0], True
            value = compute()
            db.execute('INSERT OR REPLACE INTO results VALUES (?, ?, ?)', (key, value, digest(value)))
            return value, False
    finally:
        db.close()


_OBS_CANDIDATES = 8
_OBS_READS = 256
_OBS_RESULT = 8 * 1024 * 1024


def _valid_name(name):
    return (type(name) is str and 0 < len(name) <= 1024 and '\0' not in name
            and not any(0xd800 <= ord(c) <= 0xdfff for c in name))


def _read_digest(value):
    return None if value is None else digest(value)


def _decode_footprint(raw):
    if type(raw) is not bytes or len(raw) > 2 * 1024 * 1024:
        return None
    try:
        entries = json.loads(raw)
        if not isinstance(entries, list) or len(entries) > _OBS_READS:
            return None
        seen = set()
        for entry in entries:
            if not isinstance(entry, list) or len(entry) != 2:
                return None
            name, sha = entry
            if (not _valid_name(name) or name in seen
                    or (sha is not None and (type(sha) is not str
                                             or not re.fullmatch('[0-9a-f]{64}', sha)))):
                return None
            seen.add(name)
        return entries
    except (ValueError, RecursionError):
        return None


def cached_observed_bytes(store, source, transform_id, config, read_dependency,
                          transform, *, complete, enabled=True, diagnostics=False):
    """Optional byte-only brokered dependency reuse, not an OS tracer.

    Caller establishes complete pure reads through the broker, a stable
    immutable snapshot, exact recipe/config/namespace and authorized storage
    and dependency access. None means known absence; unknown reads raise.
    Return (bytes, hit), or (bytes, hit, report) with diagnostics=True.
    The original cached_bytes interface is unchanged.
    """
    request = cache_key(source, transform_id, config)
    if type(complete) is not bool or type(enabled) is not bool:
        raise ValueError('explicit boolean coverage and cache policy required')
    if type(diagnostics) is not bool:
        raise ValueError('explicit boolean diagnostics policy required')
    report = dict.fromkeys(('candidate_checks', 'invalid_metadata', 'validator_mismatches',
                            'unavailable_reads', 'invalid_output', 'broker_fetches',
                            'broker_bytes', 'compute_calls', 'evicted_records'), 0) if diagnostics else None

    def count(key, amount=1):
        if report is not None:
            report[key] += amount

    def finish(value, hit, status):
        if report is None:
            return value, hit
        report['status'] = status
        return value, hit, report

    prefix = 'observed:' + request + ':'
    memo = {}
    memo_sha = {}
    actual = {}

    def read(name):
        if not _valid_name(name):
            raise ValueError('invalid dependency identity')
        if name not in memo:
            count('broker_fetches')
            value = read_dependency(name)
            if value is not None and type(value) is not bytes:
                raise TypeError('dependency must be immutable bytes or known absence')
            if value is not None:
                count('broker_bytes', len(value))
            memo[name] = value
        return memo[name]

    def read_sha(name):
        if name not in memo_sha:
            memo_sha[name] = _read_digest(read(name))
        return memo_sha[name]

    def observed_read(name):
        value = read(name)
        actual[name] = read_sha(name)
        return value

    def compute():
        count('compute_calls')
        result = transform(source, config, observed_read)
        if type(result) is not bytes:
            raise TypeError('transform must return bytes')
        return result

    if not enabled or not complete:
        return finish(compute(), False, 'disabled' if not enabled else 'incomplete')
    db = sqlite3.connect(Path(store), timeout=5)
    try:
        with db:
            db.execute('CREATE TABLE IF NOT EXISTS results (key TEXT PRIMARY KEY, value BLOB NOT NULL, sha TEXT NOT NULL)')
            db.execute('CREATE TABLE IF NOT EXISTS observed_candidates (request TEXT NOT NULL, key TEXT PRIMARY KEY, footprint BLOB NOT NULL)')
            db.execute('CREATE INDEX IF NOT EXISTS observed_request ON observed_candidates(request)')
        rows = db.execute('SELECT key, footprint FROM observed_candidates WHERE request=? ORDER BY rowid DESC LIMIT ?',
                          (request, _OBS_CANDIDATES)).fetchall()
        for key, raw in rows:
            count('candidate_checks')
            entries = _decode_footprint(raw)
            if entries is None or key != prefix + digest(raw):
                count('invalid_metadata')
                continue
            try:
                if not all(read_sha(name) == sha for name, sha in entries):
                    count('validator_mismatches')
                    continue
            except OSError:
                count('unavailable_reads')
                continue
            row = db.execute('SELECT value, sha FROM results WHERE key=? AND length(value)<=?',
                             (key, _OBS_RESULT)).fetchone()
            if row is not None and type(row[0]) is bytes and digest(row[0]) == row[1]:
                return finish(row[0], True, 'hit')
            count('invalid_output')

        value = compute()
        if len(actual) > _OBS_READS or len(value) > _OBS_RESULT:
            return finish(value, False, 'limit')
        raw = json.dumps(list(actual.items()), ensure_ascii=True,
                         separators=(',', ':')).encode('ascii')
        if len(raw) > 2 * 1024 * 1024:
            return finish(value, False, 'limit')
        key = prefix + digest(raw)
        with db:
            db.execute('BEGIN IMMEDIATE')
            row = db.execute('SELECT value, sha FROM results WHERE key=? AND length(value)<=?',
                             (key, _OBS_RESULT)).fetchone()
            if (row is not None and type(row[0]) is bytes and digest(row[0]) == row[1]
                    and row[0] != value):
                raise ValueError('observed transform determinism conflict')
            db.execute('INSERT OR REPLACE INTO results VALUES (?, ?, ?)', (key, value, digest(value)))
            db.execute('INSERT OR REPLACE INTO observed_candidates VALUES (?, ?, ?)', (request, key, raw))
            old = db.execute('SELECT key FROM observed_candidates WHERE request=? ORDER BY rowid DESC LIMIT -1 OFFSET ?',
                             (request, _OBS_CANDIDATES)).fetchall()
            for (stale,) in old:
                count('evicted_records')
                db.execute('DELETE FROM observed_candidates WHERE request=? AND key=?', (request, stale))
                if type(stale) is str and stale.startswith(prefix):
                    db.execute('DELETE FROM results WHERE key=?', (stale,))
        return finish(value, False, 'published')
    finally:
        db.close()
