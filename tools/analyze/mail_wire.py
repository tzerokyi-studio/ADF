"""Observe a bounded MIME message, not SMTP routing or delivery."""
from email import policy
from email.parser import BytesParser
from hashlib import sha256


def observe_mail(raw):
    if type(raw) is not bytes or not raw or len(raw) > 8 * 1024 * 1024:
        raise ValueError('nonempty MIME bytes up to 8 MiB required')
    msg = BytesParser(policy=policy.default).parsebytes(raw)
    headers = {}
    for name in ('From', 'Sender', 'To', 'Cc', 'Bcc', 'Reply-To', 'Subject', 'Message-ID'):
        values = msg.get_all(name, [])
        if len(values) > 1 or any(v.defects for v in values):
            raise ValueError('ambiguous or malformed header')
        if name in ('Subject', 'Message-ID'):
            headers[name] = str(values[0]) if values else None
        else:
            headers[name] = [a.addr_spec for v in values for a in v.addresses]
    parts = []
    for part in msg.walk():
        if part.defects or any(getattr(v, 'defects', ()) for _, v in part.items()):
            raise ValueError('malformed MIME part')
        if part.is_multipart():
            if part.get_content_type() not in ('multipart/mixed', 'multipart/alternative'):
                raise ValueError('unsupported multipart type')
            continue
        encoding = (part.get('Content-Transfer-Encoding') or '7bit').lower()
        if encoding not in ('7bit', '8bit', 'binary', 'base64', 'quoted-printable'):
            raise ValueError('unsupported transfer encoding')
        payload = part.get_payload(decode=True)
        if type(payload) is not bytes or part.defects:
            raise ValueError('invalid payload')
        parts.append(dict(content_type=part.get_content_type(),
                          disposition=part.get_content_disposition(),
                          filename=part.get_filename(), charset=part.get_content_charset(),
                          size=len(payload), sha256=sha256(payload).hexdigest()))
    if not parts:
        raise ValueError('no leaf payload')
    return dict(wire_sha256=sha256(raw).hexdigest(), headers=headers,
                bcc_header_present='Bcc' in msg, parts=parts)
