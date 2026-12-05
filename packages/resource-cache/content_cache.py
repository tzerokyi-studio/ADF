"""Bounded, private, derived byte-result cache; no authority or freshness proof."""
from dataclasses import dataclass
from hashlib import sha256
from pathlib import Path
from tempfile import NamedTemporaryFile
from typing import Callable
import os


@dataclass(frozen=True, slots=True)
class Result:
    value: bytes
    status: str


def _key(source: bytes, recipe: str, variant: bytes) -> bytes:
    h = sha256(b'adf-content-cache-v1\0')
    for part in (recipe.encode('utf-8'), variant, sha256(source).digest()):
        h.update(len(part).to_bytes(8, 'big'))
        h.update(part)
    return h.hexdigest().encode('ascii')


def reuse(root: Path, source: bytes, recipe: str, variant: bytes,
          compute: Callable[[bytes], bytes], *, enabled: bool = True,
          max_result: int = 8 * 1024 * 1024) -> Result:
    """Use only for bounded pure work and a caller-owned private cache directory.

    Recipe identifies implementation/provider revision; variant binds all other
    result-affecting inputs. Caller owns input limits, authority and retention.
    """
    if type(source) is not bytes or type(variant) is not bytes or not isinstance(recipe, str) or not recipe:
        raise ValueError('immutable bytes and nonempty recipe required')
    if type(max_result) is not int or max_result <= 0:
        raise ValueError('positive result limit required')

    def run() -> bytes:
        value = compute(source)
        if type(value) is not bytes:
            raise TypeError('compute must return bytes')
        return value

    if not enabled:
        return Result(run(), 'bypass')
    key = _key(source, recipe, variant)
    path = Path(root) / key.decode('ascii')
    try:
        with path.open('rb') as f:
            data = f.read(128 + max_result + 1)
        value = data[128:]
        if (128 <= len(data) <= 128 + max_result and data[:64] == key
                and data[64:128] == sha256(value).hexdigest().encode('ascii')):
            return Result(value, 'hit')
    except OSError:
        pass
    value = run()
    if len(value) > max_result:
        return Result(value, 'miss-unstored')
    temporary = None
    try:
        path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
        with NamedTemporaryFile(dir=path.parent, delete=False) as f:
            temporary = f.name
            f.write(key + sha256(value).hexdigest().encode('ascii') + value)
        os.replace(temporary, path)
        temporary = None
        return Result(value, 'miss-stored')
    except OSError:
        return Result(value, 'miss-unstored')
    finally:
        if temporary is not None:
            try:
                os.unlink(temporary)
            except OSError:
                pass
