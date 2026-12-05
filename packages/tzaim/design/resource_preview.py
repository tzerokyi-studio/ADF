"""Offline reference specimen of selected design tokens, not target UI proof."""
from html import escape
from fractions import Fraction
import re

from packages.tzaim.design.token_export import export
from packages.tzaim.design.palette_derive import _check


def render(title, colors, fonts=None, spacing=None, *, lang, direction):
    """Pure HTML: explicit language, direction and palette; no remote assets."""
    if (not isinstance(title, str) or not title.strip()
            or not isinstance(lang, str)
            or not re.fullmatch(r'[A-Za-z]{2,8}(?:-[A-Za-z0-9]{1,8})*', lang)
            or direction not in ('ltr', 'rtl')):
        raise ValueError('explicit title, language and direction required')
    if not isinstance(colors, dict) or not {'background', 'foreground'} <= colors.keys():
        raise ValueError('selected background and foreground required')
    out = export(colors, fonts, spacing)
    rows = []
    pairs = {'background': 'foreground', 'card': 'card-foreground',
             'muted': 'muted-foreground', 'primary': 'on-primary',
             'secondary': 'on-secondary', 'accent': 'on-accent',
             'destructive': 'on-destructive'}
    for role, value in sorted(colors.items()):
        pair = pairs.get(role)
        check = _check(value, colors.get(pair), Fraction(9, 2)) if pair else None
        if check is None:
            result = 'Not a declared text pair'
        elif check['ratio'] is None:
            result = 'UNKNOWN (missing or alpha value)'
        else:
            result = f"{check['ratio']:.2f}:1 nominal / {check['verdict']}"
        rows.append(f'<tr><th scope="row">{escape(role)}</th>'
                    f'<td><span aria-hidden="true" class="sample" style="background:{value}"></span>'
                    f'{escape(value)}</td><td>{escape(result)}</td></tr>')
    font_css = 'font-family:var(--font-body),sans-serif;' if fonts and 'body' in fonts else ''
    heading_css = 'font-family:var(--font-heading),sans-serif;' if fonts and 'heading' in fonts else ''
    return (
        f'<!doctype html><html lang="{escape(lang, quote=True)}" dir="{direction}">'
        '<head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">'
        f'<title>{escape(title)}</title><style>{out["css"]}'
        'body{font:16px/1.5 system-ui,sans-serif;margin:1rem;color:#171717;background:#fff}'
        'main{max-width:64rem;margin:auto}table{width:100%;border-collapse:collapse}'
        'th,td{text-align:start;padding:.5rem;border-bottom:1px solid #ccc;overflow-wrap:anywhere}'
        '.sample{display:inline-block;width:1.5em;height:1.5em;border:1px solid #777;margin-inline-end:.5em}'
        '.specimen{padding:1rem;background:var(--color-background);color:var(--color-foreground);'
        + font_css + '} .specimen h2{' + heading_css + '}'
        '</style></head><body><main>'
        f'<h1>{escape(title)}</h1><p>Reference specimen only. Nominal opaque text-pair checks at 4.5:1; '
        'not rendered accessibility or a component approval.</p>'
        '<section class="specimen"><h2>Heading sample</h2><p>Body text sample 0123456789.</p></section>'
        '<table><caption>Selected palette</caption><thead><tr><th scope="col">Role</th>'
        '<th scope="col">Value</th><th scope="col">Pair check</th></tr></thead><tbody>'
        + ''.join(rows) + '</tbody></table></main></body></html>'
    )
