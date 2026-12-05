"""Scoped verifier for flat string catalogs using simple Python named fields."""
from string import Formatter


class UnsupportedMessage(ValueError):
    pass


def _fields(message):
    names = set()
    for _, field, spec, conversion in Formatter().parse(message):
        if field is None:
            continue
        if not field.isidentifier() or spec or conversion is not None:
            raise UnsupportedMessage('outside simple named-field grammar')
        names.add(field)
    message.format_map({name: 'sample' for name in names})
    return names


def compare(source, target):
    """Compare exact keys and named-field sets, not translation meaning.

    Inputs are already decoded flat dictionaries of strings. Caller must use
    this grammar in the application; no ICU, Rust, markup or plural proof.
    Reordering and repetition of named fields are permitted.
    """
    for catalog in (source, target):
        if not isinstance(catalog, dict) or any(
            not isinstance(k, str) or not isinstance(v, str)
            for k, v in catalog.items()
        ):
            return {'verdict': 'UNKNOWN', 'issues': [],
                    'unknown': ['unsupported_catalog_shape']}
    issues, unknown = [], []
    for key in sorted(source.keys() - target.keys()):
        issues.append((key, 'missing_key'))
    for key in sorted(target.keys() - source.keys()):
        issues.append((key, 'extra_key'))
    for key in sorted(source.keys() & target.keys()):
        try:
            expected = _fields(source[key])
        except ValueError:
            unknown.append((key, 'unsupported_or_invalid_source'))
            continue
        try:
            actual = _fields(target[key])
        except UnsupportedMessage:
            unknown.append((key, 'unsupported_target_grammar'))
            continue
        except ValueError:
            issues.append((key, 'invalid_target_message'))
            continue
        if actual != expected:
            issues.append((key, 'field_mismatch'))
    return {'verdict': 'FAIL' if issues else 'UNKNOWN' if unknown else 'PASS',
            'issues': issues, 'unknown': unknown}
