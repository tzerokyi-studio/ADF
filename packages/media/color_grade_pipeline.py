"""Media color recipes: one ordered, reusable RGB transform for preview and export.

Parameter Quarks are derived from color-grade-ai, MIT (see color_grade_LICENSE.txt).
This implementation is a candidate port, not a claim of original numerical parity.
"""
from colorsys import rgb_to_hls, hls_to_rgb
from math import cos, pi, isfinite
from pathlib import Path
import json
from color_grade import _rgb, clamp, luma, display_linear, map_linear_luma, bake_cube


def _mix(a, b, t):
    return a + (b - a) * t


def _hue_window(h, center, width, soft):
    d = abs((h - center + 180) % 360 - 180)
    if soft <= 0:
        return float(d <= width)
    t = clamp((d - width + soft) / (2 * soft))
    return (1 + cos(pi * t)) / 2


def _window(v, lo, hi, soft):
    if not lo <= v <= hi:
        return 0.
    return min(1., (v - lo) / soft, (hi - v) / soft) if soft > 0 else 1.


def _knee(y, start, ceiling):
    if y <= start:
        return y
    t = (y - start) / (1 - start)
    return start + (ceiling - start) * (2 * t - t * t)


def _curve(p, curve, model):
    if model == 'legacy':
        h, l, s = rgb_to_hls(*p)
        return hls_to_rgb(h, clamp(curve(l)), s)
    lin = display_linear(p)
    y = luma(lin)
    target = clamp(curve(y ** (1/2.4))) ** 2.4
    if abs(target-y) < 1e-12:
        return p
    return map_linear_luma(lin, target)[0]


def apply_pipeline(pixel, pipeline, strength=1., *, model='linear'):
    """Apply ordered global color operations; strength acts on parameters.

    Hue windows are chromatic qualifiers, not semantic skin masks.
    Returns RGB; profile, region selection and creative acceptance are caller owned.
    """
    p = _rgb(pixel)
    if model not in ('linear','legacy') or not isfinite(strength) or not 0 <= strength <= 1:
        raise ValueError('invalid model/strength')
    if strength == 0:
        return p
    orig_l = rgb_to_hls(*p)[1]
    for c in pipeline:
        h,l,s = rgb_to_hls(*p)
        hd = h*360
        op = c['step']
        a = strength
        if op == 'rgb_rebalance':
            ramp = clamp(max(p)/c['gain_ramp']) if c['gain_ramp'] else 1.
            p = tuple(clamp(v * _mix(1,c[k],a*ramp)) for v,k in zip(p,('r_gain','g_gain','b_gain')))
            orig_l = rgb_to_hls(*p)[1]
        elif op == 'exposure':
            gamma = _mix(1,c['gamma'],a)
            lift = c['shadow_lift']*a
            p = _curve(p, lambda y: (y+lift*(1-y))**gamma,model)
        elif op == 'highlight_protect':
            p = _curve(p,lambda y:_mix(y,_knee(y,c['knee_start'],c['knee_ceiling']),a),model)
        elif op == 'black_crush':
            def crush(y):
                if y >= c['transition_end']:
                    return y
                z = y ** _mix(1,c['crush_gamma'],a)
                t = clamp((y-c['black_threshold'])/(c['transition_end']-c['black_threshold']))
                return _mix(z,y,t*t*(3-2*t))
            p = _curve(p,crush,model)
        elif op == 'global_sat':
            p = hls_to_rgb(h,l,clamp(s*_mix(1,c['boost'],a)))
        elif op == 'hue_desat':
            if s > c.get('min_sat',0):
                w = a*_hue_window(hd,c['hue_center'],c['hue_width'],c['softness'])
                if 'sat_scaling_ref' in c:
                    w *= clamp(s/c['sat_scaling_ref'])
                p = hls_to_rgb((h+c.get('hue_shift',0)*w/360)%1,l,clamp(s*_mix(1,c['sat_reduce'],w)))
        elif op == 'skin_correction':
            if s > c.get('min_sat',.04):
                w = a*_hue_window(hd,c['hue_center'],c['hue_width'],c['hue_soft'])
                w *= _window(orig_l,c['lum_low'],c['lum_high'],c['lum_soft'])
                w *= _window(s,c['sat_low'],c['sat_high'],c['sat_soft'])
                if w > .01:
                    if c.get('adaptive_desat'):
                        excess = max(s-c['desat_sat_ref'],0)/c['desat_sat_range']
                        s *= _mix(1,c['desat_baseline']-c['desat_range']*excess,w)
                    p = hls_to_rgb((h+c['hue_shift']*w/360)%1,l,clamp(s))
        elif op == 'shadow_sat_boost':
            if c['range_low'] < orig_l < c['range_high']:
                w = (c['range_high']-orig_l)/(c['range_high']-c['range_low'])
                p = hls_to_rgb(h,l,clamp(s*(1+c['boost']*w*a)))
        elif op == 'global_highlight_desat':
            if l > c['threshold']:
                w = (l-c['threshold'])/(1-c['threshold'])
                p = hls_to_rgb(h,l,clamp(s*(1-w*c['desat_amount']*a)))
        elif op in ('skin_rolloff','skin_highlight'):
            skin = _hue_window(hd,c['skin_hue_center'],c['skin_hue_width'],c['skin_softness'])
            if op == 'skin_rolloff':
                w = a*skin*clamp(s/.1) if s > c.get('min_sat',.03) else 0.
                p = _curve(p,lambda y:_mix(y,_knee(y,c['knee_start'],c['knee_ceiling']),w),model)
            else:
                w = a*skin*clamp(s/c['min_sat_ratio'])
                hot = [0.]
                def protect(y):
                    if y > c['knee_start'] and w > .1:
                        hot[0] = (y-c['knee_start'])/(1-c['knee_start'])
                        return _mix(y,_knee(y,c['knee_start'],c['knee_ceiling']),w)
                    return _mix(y,_knee(y,c['global_knee'],c['global_ceiling']),a*(1-w))
                p = _curve(p,protect,model)
                h,l,s = rgb_to_hls(*p)
                p = hls_to_rgb(h,l,clamp(s*_mix(1,c['hot_desat'],hot[0]*w)))
        else:
            raise ValueError('unknown color operation: '+str(op))
        p = tuple(clamp(v) for v in p)
    return p


def load_recipes():
    return json.loads(Path(__file__).with_name('color_grade_presets.json').read_text(encoding='utf-8'))


def resolve_recipe(name, strength=1.):
    data = load_recipes()
    if not isfinite(strength) or not 0 <= strength <= 1:
        raise ValueError('invalid strength')
    name = data['aliases'].get(name,name)
    def node(key, amount):
        return {'pipeline':[dict(data['operations'][op]) for op in data['presets'][key]],
                'strength':amount}
    if name in data['presets']:
        return [node(name,strength)]
    for group in ('creative','variants'):
        if name in data[group]:
            return [node(key,a*strength) for key,a in data[group][name]]
    raise KeyError(name)


def apply_chain(pixel, chain, *, model='linear'):
    for node in chain:
        pixel = apply_pipeline(pixel,node['pipeline'],node['strength'],model=model)
    return _rgb(pixel)


def chain_cube(chain, *, size=33, model='linear'):
    return bake_cube(lambda p:apply_chain(p,chain,model=model),size=size)


def preview_pixels(pixels, chain, *, model='linear'):
    """Use the same parameter path as the baked LUT, not output blending."""
    return [apply_chain(p,chain,model=model) for p in pixels]
