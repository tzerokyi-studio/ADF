"""Bounded lexical BM25 ranking over caller-selected local documents."""
from collections import Counter
from math import isfinite, log
import re
import unicodedata


def _normalizer(aliases, arabic_marks):
    """Compile an explicit, single-pass search normalization policy."""
    if type(arabic_marks) is not bool or (aliases is not None and not isinstance(aliases, dict)):
        raise ValueError('invalid normalization policy')

    def base(text):
        value = unicodedata.normalize('NFKC', text).casefold()
        if arabic_marks:
            value = re.sub(r'[\u0617-\u061a\u064b-\u0652\u0640]', '', value)
        return value

    mapping = {}
    for key, value in (aliases or {}).items():
        if not isinstance(key, str) or not isinstance(value, str):
            raise ValueError('aliases must map text to text')
        key, value = base(key).strip(), base(value).strip()
        if not re.search(r'\w', key) or not re.search(r'\w', value) or key in mapping:
            raise ValueError('empty or conflicting normalized alias')
        mapping[key] = value
    pattern = (re.compile(r'(?<!\w)(?:' + '|'.join(
        re.escape(key) for key in sorted(mapping, key=lambda k: (-len(k), k))) + r')(?!\w)')
        if mapping else None)

    def normalize(text):
        value = base(text)
        return pattern.sub(lambda m: mapping[m.group()], value) if pattern else value

    return normalize


def tokenize(text):
    return re.findall(r'\w+', unicodedata.normalize('NFKC', text).casefold())


def _tokens(text, normalize):
    return re.findall(r'\w+', normalize(text))


def rank(documents, query, *, min_coverage, min_score=0, min_margin=0, limit=20,
         aliases=None, arabic_marks=False, min_result_coverage=0):
    """Return identity/score and abstention diagnostics, not a design choice.

    Corpus and thresholds are caller-owned. No hidden fallback or network.
    """
    if (not isinstance(documents, dict)
            or any(not isinstance(k, str) or not k or not isinstance(v, str)
                   for k, v in documents.items())
            or not isinstance(query, str) or not query.strip()
            or type(limit) is not int or not 1 <= limit <= 50
            or any(type(v) not in (int, float) or not isfinite(v)
                   for v in (min_coverage, min_score, min_margin, min_result_coverage))
            or not 0 <= min_coverage <= 1 or not 0 <= min_result_coverage <= 1
            or min_score < 0 or min_margin < 0):
        raise ValueError('invalid corpus, query, limit or thresholds')
    normalize = _normalizer(aliases, arabic_marks)
    query_terms = _tokens(query, normalize)
    docs = {key: _tokens(value, normalize) for key, value in documents.items()}
    n = len(docs)
    avg = sum(map(len, docs.values())) / n if n else 0
    df = Counter(term for words in docs.values() for term in set(words))
    unique = set(query_terms)
    coverage = len(unique & df.keys()) / len(unique) if unique else 0
    scores = []
    for key, words in docs.items():
        counts = Counter(words)
        score = 0.0
        if avg:
            for term in query_terms:
                freq = counts[term]
                if freq:
                    idf = log(1 + (n - df[term] + .5) / (df[term] + .5))
                    score += idf * freq * 2.5 / (freq + 1.5 * (.25 + .75 * len(words) / avg))
        scores.append((key, score))
    if min_result_coverage:
        scores = [(key, score) for key, score in scores
                  if unique and len(unique & set(docs[key])) / len(unique) >= min_result_coverage]
    scores.sort(key=lambda item: (-item[1], item[0]))
    top = scores[0][1] if scores else 0
    runner = scores[1][1] if len(scores) > 1 else 0
    margin = top - runner
    abstained = top <= min_score or coverage < min_coverage or margin < min_margin
    positive = [(key, score) for key, score in scores if score > 0]
    return {'status': 'UNKNOWN' if abstained else 'MATCHED',
            'coverage': coverage, 'top_score': top, 'margin': margin,
            'matches': [] if abstained else [
                {'key': key, 'score': score} for key, score in positive[:limit]],
            'truncated': not abstained and len(positive) > limit}


def suggest_terms(documents, query, *, min_coverage, min_score=0, min_margin=0,
                  min_similarity=0.72, limit=6, aliases=None, arabic_marks=False,
                  min_result_coverage=0):
    """Suggest retry vocabulary only after abstention, without rewriting the query."""
    from difflib import SequenceMatcher
    if (type(limit) is not int or not 1 <= limit <= 50
            or type(min_similarity) not in (int, float)
            or not isfinite(min_similarity) or not 0 < min_similarity <= 1):
        raise ValueError('invalid suggestion limit or similarity')
    thresholds = dict(min_coverage=min_coverage, min_score=min_score, min_margin=min_margin,
                      aliases=aliases, arabic_marks=arabic_marks,
                      min_result_coverage=min_result_coverage)
    if rank(documents, query, **thresholds)['status'] != 'UNKNOWN':
        return []
    normalize = _normalizer(aliases, arabic_marks)
    df = Counter(term for value in documents.values() for term in set(_tokens(value, normalize)))
    terms = set(_tokens(query, normalize))
    candidates = []
    for term, frequency in df.items():
        if term in terms:
            continue
        similarity = max((SequenceMatcher(None, word, term, autojunk=False).ratio()
                          for word in terms), default=0)
        if similarity >= min_similarity:
            candidates.append((-similarity, -frequency, term))
    suggestions = []
    for _, _, term in sorted(candidates):
        if rank(documents, term, **thresholds)['status'] == 'MATCHED':
            suggestions.append(term)
            if len(suggestions) == limit:
                break
    return suggestions
