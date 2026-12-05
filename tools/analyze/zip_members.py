"""Observe individual members of a bounded supplied ZIP, without extraction."""
from hashlib import sha256
from io import BytesIO
from zlib import error as ZlibError
from zipfile import ZipFile, BadZipFile, ZIP_STORED, ZIP_DEFLATED


MAX_WIRE = 8 * 1024 * 1024
MAX_DECODED = 16 * 1024 * 1024
MAX_ENTRIES = 1024


def observe(wire):
    """Return exact wire digest and central-directory members in order.

    Unsupported or unreadable entries prevent complete payload observation.
    Names are observations, never filesystem destinations.
    """
    if type(wire) is not bytes or len(wire) > MAX_WIRE:
        raise ValueError('unsupported input size or type')
    with ZipFile(BytesIO(wire)) as archive:
        infos = archive.infolist()
        if len(infos) > MAX_ENTRIES or sum(i.file_size for i in infos) > MAX_DECODED:
            raise ValueError('decoded scope exceeds budget')
        members = []
        for ordinal, info in enumerate(infos):
            row = {'ordinal': ordinal, 'name': info.orig_filename,
                   'size': info.file_size, 'attributes': info.external_attr,
                   'creator_system': info.create_system, 'sha256': None}
            if (info.compress_type in (ZIP_STORED, ZIP_DEFLATED)
                    and not info.flag_bits & 1):
                try:
                    with archive.open(info) as f:
                        payload = f.read(info.file_size + 1)
                    if len(payload) == info.file_size:
                        row['sha256'] = sha256(payload).hexdigest()
                except (BadZipFile, EOFError, RuntimeError, OSError, ZlibError):
                    pass
            members.append(row)
        return {'wire_sha256': sha256(wire).hexdigest(), 'members': members,
                'payloads_complete': all(r['sha256'] is not None for r in members)}
