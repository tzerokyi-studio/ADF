"""Export explicitly selected design values, without writing or applying them.

The JSON shape follows the pinned upstream starter's legacy DTCG-like
convention, not a claim of current DTCG schema conformance.
"""
import json
import re


def export(colors, fonts=None, spacing=None):
    """Produce source-compatible JSON and CSS from concrete approved values.

    Spacing is explicit CSS px/rem/em, never inferred from logical_pt.
    Font names are individual family strings, not arbitrary CSS fragments.
    """
    groups = {'color': colors, 'font': fonts if fonts is not None else {},
              'space': spacing if spacing is not None else {}}
    types = {'color': 'color', 'font': 'fontFamily', 'space': 'dimension'}
    if not isinstance(colors, dict) or not colors:
        raise ValueError('nonempty selected colors required')
    tokens = {'$description': 'Selected design values (legacy source-compatible token shape)',
              'semantic': {}}
    css = {}
    for group, values in groups.items():
        if not isinstance(values, dict):
            raise ValueError('token groups must be mappings')
        if not values:
            continue
        tokens[group], tokens['semantic'][group] = {}, {}
        for key, value in sorted(values.items()):
            if (not isinstance(key, str) or not re.fullmatch(r'[a-z][a-z0-9-]*', key)
                    or not isinstance(value, str)):
                raise ValueError('invalid token identity or value')
            if group == 'color':
                if not re.fullmatch(r'#[a-fA-F0-9]{6}(?:[a-fA-F0-9]{2})?', value):
                    raise ValueError('expected explicit RGB/RGBA hex')
                css_value = value
            elif group == 'font':
                if not re.fullmatch(r'[\w -]+', value) or not value.strip():
                    raise ValueError('expected one literal font family')
                css_value = value if value in {'serif', 'sans-serif', 'monospace', 'system-ui'} else '"' + value + '"'
            else:
                if not re.fullmatch(r'(?:0|[0-9]+(?:\.[0-9]+)?(?:px|rem|em))', value):
                    raise ValueError('explicit CSS dimension required')
                css_value = value
            tokens[group][key] = {'$value': value, '$type': types[group]}
            tokens['semantic'][group][key] = {
                '$value': '{' + group + '.' + key + '}', '$type': types[group]}
            css['--' + group + '-' + key] = css_value
    return {'tokens': tokens, 'json': json.dumps(tokens, indent=2, ensure_ascii=False) + '\n',
            'css': ':root {\n' + ''.join('  ' + k + ': ' + v + ';\n' for k, v in css.items()) + '}\n'}
