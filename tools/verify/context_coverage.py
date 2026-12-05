"""Bounded final-context coverage for an explicitly judged fixture."""
from collections import Counter


def ids(values):
    if not isinstance(values, (list, tuple)):
        raise ValueError('explicit ID list required')
    if any(not isinstance(x, str) or not x.strip() for x in values):
        raise ValueError('nonempty string IDs required')
    if len(set(values)) != len(values):
        raise ValueError('duplicate judgment ID')
    return set(values)


def context_coverage(required_by_topic, relevant, irrelevant, context):
    """Return exact count pairs, not inferred answer faithfulness or a gate."""
    if not isinstance(required_by_topic, dict) or not required_by_topic:
        raise ValueError('at least one explicit topic required')
    yes, no = ids(relevant), ids(irrelevant)
    if yes & no:
        raise ValueError('conflicting relevance labels')
    gold = {}
    for topic, required in required_by_topic.items():
        if not isinstance(topic, str) or not topic.strip():
            raise ValueError('invalid topic')
        group = ids(required)
        if not group or not group <= yes:
            raise ValueError('required evidence must be labeled relevant')
        gold[topic] = group
    if not isinstance(context, (list, tuple)):
        raise ValueError('ordered final context required')
    observed, slots = {}, Counter()
    for item in context:
        if not isinstance(item, (tuple, list)) or len(item) != 2:
            raise ValueError('context item must be (chunk ID, source type)')
        chunk, kind = item
        if any(not isinstance(x, str) or not x.strip() for x in item):
            raise ValueError('nonempty chunk ID and source type required')
        if chunk in observed and observed[chunk] != kind:
            raise ValueError('inconsistent source type for chunk')
        observed[chunk] = kind
        slots[kind] += 1
    seen = set(observed)
    unknown = seen - yes - no
    required = set().union(*gold.values())
    return {
        'unique_precision': (len(seen & yes), len(seen)) if seen and not unknown else None,
        'unjudged': sorted(unknown),
        'required_recall': (len(seen & required), len(required)),
        'topic_recall': {k: (len(seen & v), len(v)) for k, v in gold.items()},
        'missing_by_topic': {k: sorted(v - seen) for k, v in gold.items()},
        'source_slots': dict(sorted(slots.items())),
        'unique_source_chunks': dict(sorted(Counter(observed.values()).items())),
    }
