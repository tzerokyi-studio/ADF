"""Bounded scholarly metadata transforms; no network or evidence-quality claims."""
from dataclasses import dataclass
from urllib.parse import urlencode, unquote
import re
import unicodedata


def query_url(provider, query, *, limit=25, page=1, filters=''):
    if not query.strip() or not 1 <= limit <= 100 or page < 1:
        raise ValueError('invalid search bounds')
    if provider == 'openalex':
        base = 'https://api.openalex.org/works'
        params = {'search': query, 'per_page': limit, 'page': page}
        if filters:
            params['filter'] = filters
    elif provider == 'pubmed':
        if filters:
            raise ValueError('include PubMed filters in the explicit query')
        base = 'https://eutils.ncbi.nlm.nih.gov/entrez/eutils/esearch.fcgi'
        params = {'db': 'pubmed', 'term': query, 'retmode': 'json',
                  'retmax': limit, 'retstart': (page-1)*limit}
    else:
        raise ValueError('unsupported provider')
    return base + '?' + urlencode(params)


def abstract(index):
    if not index:
        return ''
    positions = {}
    for word, offsets in index.items():
        for i in offsets:
            if type(i) is not int or i < 0 or i in positions:
                raise ValueError('invalid or overlapping abstract positions')
            positions[i] = word
    if sorted(positions) != list(range(len(positions))):
        raise ValueError('incomplete abstract positions')
    return ' '.join(positions[i] for i in range(len(positions)))


def search_page(provider, payload):
    """Return total and observed page IDs, never infer completeness."""
    if provider == 'openalex':
        total, ids = payload['meta']['count'], [r['id'] for r in payload['results']]
    elif provider == 'pubmed':
        result = payload['esearchresult']
        total, ids = int(result['count']), result['idlist']
    else:
        raise ValueError('unsupported provider')
    if type(total) is not int or total < len(ids) or any(not isinstance(i, str) or not i for i in ids):
        raise ValueError('invalid page')
    return total, tuple(ids)


def doi(value):
    value = unquote(value.strip()).casefold()
    for prefix in ('https://doi.org/', 'http://doi.org/', 'https://dx.doi.org/', 'doi:'):
        if value.startswith(prefix):
            value = value[len(prefix):].strip()
            break
    if value and not re.fullmatch(r'10\.\d{4,}/\S+', value):
        raise ValueError('invalid DOI')
    return value


def text_key(s):
    return ' '.join(re.findall(r'\w+', unicodedata.normalize('NFKC', s).casefold()))


@dataclass(frozen=True)
class Record:
    source: str
    title: str
    year: int
    author: str
    doi: str = ''
    pmid: str = ''
    kind: str = ''


def reconcile(records):
    """Group exact identifiers; flag ambiguous title matches and ID conflicts.

    Never merge solely on title/author/year. Preserve all source observations.
    """
    records = tuple(records)
    groups = []
    for r in records:
        if not r.source or not r.title or not r.author or type(r.year) is not int:
            raise ValueError('missing observation metadata')
        if r.pmid and not re.fullmatch(r'[0-9]+', r.pmid):
            raise ValueError('invalid PMID')
        d = doi(r.doi)
        matching = [g for g in groups if any((d and doi(x.doi)==d) or (r.pmid and x.pmid==r.pmid) for x in g)]
        merged = [x for g in matching for x in g] + [r]
        groups = [g for g in groups if g not in matching] + [merged]
    conflicts, possible = [], []
    for i, g in enumerate(groups):
        if any(len({v for v in vals if v}) > 1 for vals in ([doi(r.doi) for r in g], [r.pmid for r in g], [text_key(r.title) for r in g], [r.year for r in g])):
            conflicts.append(i)
        for j, h in enumerate(groups[:i]):
            if any((text_key(a.title),a.year,text_key(a.author))==(text_key(b.title),b.year,text_key(b.author)) for a in g for b in h):
                possible.append((j,i))
    return {'groups': tuple(tuple(g) for g in groups), 'conflicts': tuple(conflicts), 'possible_duplicates': tuple(possible)}


def check_citation(claimed, observed):
    """Metadata match only; does not establish claim support or study validity."""
    for field in ('doi', 'pmid'):
        a,b = getattr(claimed,field),getattr(observed,field)
        if a and b and (doi(a)!=doi(b) if field=='doi' else a!=b):
            return 'FAIL'
    identity = bool((claimed.doi and observed.doi and doi(claimed.doi)==doi(observed.doi)) or (claimed.pmid and claimed.pmid==observed.pmid))
    if not identity:
        return 'UNKNOWN'
    for field in ('title','year','author'):
        a,b = getattr(claimed,field),getattr(observed,field)
        if not a or not b:
            return 'UNKNOWN'
        if (text_key(a)!=text_key(b) if isinstance(a,str) and isinstance(b,str) else a!=b):
            return 'FAIL'
    return 'PASS'
