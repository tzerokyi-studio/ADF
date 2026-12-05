"""Read declared HTML head metadata; no fetching or search-engine verdict."""
import json
from html.parser import HTMLParser
from urllib.parse import urljoin, urlsplit


class Head(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.active = False
        self.seen = 0
        self.closed = 0
        self.capture = None
        self.titles = []
        self.canonicals = []
        self.robots = []
        self.descriptions = []
        self.ld = []

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag == 'head':
            self.active = True
            self.seen += 1
        if not self.active:
            return
        if tag == 'title':
            self.capture = ('title', [])
        if tag == 'link' and 'canonical' in (a.get('rel') or '').lower().split():
            self.canonicals.append(a.get('href'))
        if tag == 'meta':
            name = (a.get('name') or '').lower()
            if name == 'robots':
                self.robots.append(a.get('content'))
            if name == 'description':
                self.descriptions.append(a.get('content'))
        if tag == 'script' and (a.get('type') or '').lower() == 'application/ld+json':
            self.capture = ('script', [])

    def handle_data(self, data):
        if self.active and self.capture:
            self.capture[1].append(data)

    def handle_endtag(self, tag):
        if self.active and self.capture and tag == self.capture[0]:
            value = ''.join(self.capture[1])
            if tag == 'title':
                self.titles.append(value)
            else:
                try:
                    json.loads(value, parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
                    self.ld.append(True)
                except (ValueError, RecursionError):
                    self.ld.append(False)
            self.capture = None
        if tag == 'head':
            self.active = False
            self.closed += 1


def head_metadata(html):
    """Explicit single closed head in decoded HTML; not an HTML5 DOM parser."""
    if not isinstance(html, str):
        raise TypeError('decoded HTML string required')
    p = Head()
    p.feed(html)
    p.close()
    if p.seen != 1 or p.closed != 1 or p.capture is not None:
        raise ValueError('explicit single closed head required')
    return dict(titles=p.titles, canonicals=p.canonicals, robots=p.robots,
                descriptions=p.descriptions, json_ld_syntax=p.ld)


def canonical_chain(start, pages):
    """Follow declared canonical links in a supplied exact URL snapshot only."""
    def valid(url):
        try:
            p = urlsplit(url)
            return p.scheme in ('http', 'https') and bool(p.hostname) and not p.fragment
        except (ValueError, TypeError, AttributeError):
            return False

    if not isinstance(start, str) or not valid(start):
        raise ValueError('absolute HTTP(S) start required')
    path = []
    current = start
    while True:
        if current in path:
            return 'cycle', path + [current]
        path.append(current)
        if current not in pages:
            return 'unobserved', path
        links = pages[current]
        if not isinstance(links, list) or len(links) > 1:
            return 'ambiguous', path
        if not links:
            return 'undeclared', path
        href = links[0]
        if not isinstance(href, str) or not href.strip():
            return 'invalid', path
        try:
            target = urljoin(current, href)
        except ValueError:
            return 'invalid', path
        if not valid(target):
            return 'invalid', path
        if target == current:
            return 'self', path
        current = target
