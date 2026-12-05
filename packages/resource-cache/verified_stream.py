"""Optional native immutable-file publication; no store or path selection."""
import hashlib
import os
from pathlib import Path
import re
import stat
from tempfile import NamedTemporaryFile

CHUNK=64*1024


def _transfer(reader, output, size, expected):
    h=hashlib.sha256()
    remaining=size
    while remaining:
        n=min(CHUNK,remaining)
        data=reader.read(n)
        if type(data) is not bytes or not data or len(data)>n:
            raise ValueError('short or invalid stream')
        h.update(data)
        if output is not None and output.write(data)!=len(data):
            raise OSError('short staging write')
        remaining-=len(data)
    end=reader.read(1)
    if type(end) is not bytes or end!=b'' or h.hexdigest()!=expected:
        raise ValueError('stream length or digest mismatch')


def publish_verified_stream(destination, reader, *, size, sha256, max_bytes):
    """Publish exact authorized bytes once, without overwriting a destination.

    Trusted stable private parent, cooperating immutable publishers, regular
    files and native same-directory hard links required. Caller owns size
    budget, reader lifetime, timeout and authority. Not crash durability.
    """
    if (type(size) is not int or type(max_bytes) is not int
            or not 0<=size<=max_bytes or type(sha256) is not str
            or not re.fullmatch('[0-9a-f]{64}',sha256)):
        raise ValueError('explicit size, budget and SHA-256 required')
    path=Path(destination)
    if not stat.S_ISDIR(path.parent.lstat().st_mode):
        raise ValueError('trusted real parent directory required')

    def existing():
        try:
            fd=os.open(path,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK)
        except FileNotFoundError:
            return False
        with os.fdopen(fd,'rb') as stream:
            info=os.fstat(stream.fileno())
            if not stat.S_ISREG(info.st_mode) or info.st_size!=size:
                raise ValueError('existing destination type or size mismatch')
            _transfer(stream,None,size,sha256)
        return True

    if existing():
        return 'existing'
    temporary=None
    try:
        with NamedTemporaryFile(dir=path.parent,delete=False) as output:
            temporary=output.name
            _transfer(reader,output,size,sha256)
        try:
            os.link(temporary,path)
        except FileExistsError:
            if not existing():
                raise OSError('competing publication disappeared')
            return 'existing'
        return 'published'
    finally:
        if temporary is not None:
            os.unlink(temporary)


def verify_replayed_prefix(reader, prefix, *, offset, max_bytes):
    """Consume and compare an exact previously received prefix on a reopened stream.

    Both inputs are caller-owned readers at byte zero in the same encoding.
    Return the reopened reader positioned at offset. No retry, publication,
    identity inference, reader close or acceptance of the remaining suffix.
    """
    if (type(offset) is not int or type(max_bytes) is not int
            or not 0 <= offset <= max_bytes):
        raise ValueError('explicit bounded replay offset required')
    def exact(stream,n):
        parts=[]
        remaining=n
        while remaining:
            data=stream.read(remaining)
            if type(data) is not bytes or not data or len(data)>remaining:
                raise ValueError('short or invalid replay prefix')
            parts.append(data)
            remaining-=len(data)
        return b''.join(parts)
    left=offset
    while left:
        n=min(CHUNK,left)
        if exact(reader,n)!=exact(prefix,n):
            raise ValueError('replayed prefix mismatch')
        left-=n
    if prefix.read(1)!=b'':
        raise ValueError('stored prefix length mismatch')
    return reader
