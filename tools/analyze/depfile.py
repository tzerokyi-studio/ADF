"""Bounded compiler-style dependency record parsing, not a Make interpreter."""


def parse_records(data):
    """One target per record, explicit escapes, no variable/rule evaluation."""
    if type(data) is not bytes or len(data)>1024*1024 or b'\0' in data:
        raise ValueError('bounded depfile bytes required')
    text=data.decode('utf-8')
    result=[]
    words=[]
    token=[]
    target=None
    i=0
    def flush():
        if token:
            words.append(''.join(token))
            token.clear()
    def finish():
        nonlocal target
        flush()
        if target is None:
            if words:
                raise ValueError('missing colon')
        else:
            result.append((target,tuple(words)))
        target=None
        words.clear()
    while i<len(text):
        c=text[i]
        i+=1
        if c=='\\':
            if text.startswith('\r\n',i) or text.startswith('\n',i):
                if token:
                    raise ValueError('ambiguous continuation inside name')
                i+=2 if text.startswith('\r\n',i) else 1
                continue
            if i==len(text) or text[i] not in ' \t\\:#':
                raise ValueError('unsupported escape')
            token.append(text[i])
            i+=1
        elif c=='#':
            if token:
                raise ValueError('ambiguous unescaped hash inside name')
            flush()
            while i<len(text) and text[i]!='\n':
                i+=1
        elif c==':':
            flush()
            if target is not None or len(words)!=1:
                raise ValueError('exactly one target required')
            target=words.pop()
        elif c=='\n':
            finish()
        elif c in ' \t':
            flush()
        elif c in '$;|%\r':
            raise ValueError('unsupported Make syntax')
        else:
            token.append(c)
    finish()
    return result


def dependencies(data, target):
    if type(target) is not str or not target:
        raise ValueError('explicit target required')
    matches=[deps for name,deps in parse_records(data) if name==target]
    if len(matches)!=1:
        return dict(state='UNKNOWN',dependencies=None)
    return dict(state='OBSERVED',dependencies=list(dict.fromkeys(matches[0])))
