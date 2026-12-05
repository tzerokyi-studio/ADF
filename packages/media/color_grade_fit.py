"""Closed-loop grade analysis; targets are explicit creative policy, not facts."""
from colorsys import rgb_to_hls
from math import atan2, cos, sin, radians, degrees, sqrt, isfinite, log
from statistics import mean, median, pvariance
from color_grade import _patch, luma, SPACE
from color_grade_pipeline import preview_pixels, resolve_recipe, load_recipes


def quantile(values, q):
    rows = sorted(values)
    i = (len(rows)-1)*q
    lo = int(i)
    return rows[lo]+(rows[min(lo+1,len(rows)-1)]-rows[lo])*(i-lo)


def _purity(p):
    return 1-min(p)/max(p) if max(p)>1e-9 else 0.


def skin_score(p):
    """Color-locus likelihood only; wood, lights and makeup can overlap."""
    r,g,b = [v*255 for v in p]
    cb = 128-.168736*r-.331264*g+.5*b
    cr = 128+.5*r-.418688*g-.081312*b
    along = (cb-112-cr+149)/sqrt(2)
    across = (cb-112+cr-149)/sqrt(2)
    return (along/17)**2+(across/(8 if across>=0 else 4.5))**2


def measure(pixels):
    rows = _patch(pixels)
    y = [luma(p) for p in rows]
    low,high = quantile(y,.01),quantile(y,.99)
    skin = [p for p in rows if .1<=luma(p)<=.96 and skin_score(p)<=1]
    hues = [rgb_to_hls(*p)[0]*360 for p in skin if max(p)>min(p)]
    hue = degrees(atan2(sum(sin(radians(h)) for h in hues),
                        sum(cos(radians(h)) for h in hues)))%360 if hues else None
    neutral = [p for p in rows if skin_score(p)>1 and _purity(p)<.45 and .05<luma(p)<.98]
    norms = tuple(mean(p[c]**6 for p in neutral)**(1/6) for c in range(3)) if neutral else None
    gains = (norms[1]/norms[0],1.,norms[1]/norms[2]) if norms and min(norms)>1e-9 else None
    bright = [p for p in neutral if luma(p)>=high]
    white_patch = tuple(mean(p[c] for p in bright) for c in range(3)) if bright else None
    wp_gains = (white_patch[1]/white_patch[0],1.,white_patch[1]/white_patch[2]) if white_patch and min(white_patch)>1e-9 else None
    blended = tuple(.6*a+.4*b for a,b in zip(gains,wp_gains)) if gains and wp_gains else gains
    shadow_threshold=quantile(y,.05)
    shadow_rows = [p for p in rows if luma(p)<shadow_threshold]
    shadow_rgb = tuple(mean(p[c] for p in shadow_rows) for c in range(3)) if shadow_rows else None
    rg = [(p[0]-p[1])*255 for p in rows]
    yb = [((p[0]+p[1])/2-p[2])*255 for p in rows]
    return dict(black=low,white=high,median=median(y),shadow=quantile(y,.05),
                highlight=quantile(y,.95),span=high-low,
                midpoint=(median(y)-low)/max(high-low,1e-9),
                purity=mean(_purity(p) for p in rows),
                colorfulness=sqrt(pvariance(rg)+pvariance(yb))+.3*sqrt(mean(rg)**2+mean(yb)**2),
                skin_hue=hue if len(skin)/len(rows)>=.01 else None,
                skin_fraction=len(skin)/len(rows),neutral_count=len(neutral),
                gains=gains,white_patch_gains=wp_gains,blended_gains=blended,
                mean_luma=mean(y),highlight_fraction=mean(v>.92 for v in y),
                shadow_mean=mean(luma(p) for p in shadow_rows) if shadow_rows else None,
                shadow_dispersion=sqrt(pvariance(luma(p) for p in shadow_rows)) if shadow_rows else None,
                shadow_rgb=shadow_rgb,shadow_cast=max(shadow_rgb)-min(shadow_rgb) if shadow_rgb else None,
                channel_mean=tuple(mean(p[c] for p in rows) for c in range(3)),
                endpoint_fraction=mean(any(v>=.999 for v in p) for p in rows),
                count=len(rows))


def footage_shape(pixels, *, declared=None):
    """Shape hypothesis only. Only a declared, established profile authorizes grading."""
    m = measure(pixels)
    signals = [k for k,v in dict(raised_black=m['black']>.06,
               limited_highlights=m['white']<.8,compressed_range=m['span']<.55,
               low_purity=m['purity']<.35).items() if v]
    kind = ('log-like' if m['midpoint']>.52 else 'ambiguous') if len(signals)>=3 else 'display-like'
    return dict(shape=kind,signals=signals,metrics=m,declared=declared,
                can_grade=declared==SPACE)


def aggregate(frames, *, tolerances):
    """Robust median/IQR and full observed range; caller selects meaningful spread limits."""
    metrics = [measure(f) for f in frames]
    if not metrics:
        return dict(status='UNKNOWN',reason='no frame observations')
    summary,variation = {},{}
    for key,limit in tolerances.items():
        if not isfinite(limit) or limit<0:
            raise ValueError('invalid tolerance')
        vals = [m[key] for m in metrics]
        if any(v is None or not isinstance(v,(int,float)) for v in vals):
            return dict(status='UNKNOWN',reason='missing scalar '+key)
        summary[key]=median(vals)
        variation[key]=dict(iqr=quantile(vals,.75)-quantile(vals,.25),
                            range=max(vals)-min(vals))
    split = [k for k,v in variation.items() if v['range']>tolerances[k]]
    return dict(status='SPLIT' if split else 'CONSISTENT',split=split,
                median=summary,variation=variation,observed_frames=len(metrics))


def _hue_gap(a,b):
    return abs((a-b+180)%360-180)


def _score(m, targets):
    terms = []
    for key,target in targets.items():
        if key=='neutral':
            if m['gains'] is None:
                return None
            terms.append(max(abs(v-1) for v in m['gains']))
        elif key=='skin_hue':
            if m[key] is None:
                return None
            terms.append(_hue_gap(m[key],target)/180)
        elif key=='colorfulness':
            if isinstance(target,(list,tuple)):
                lo,hi=target
                terms.append(max(lo-m[key],m[key]-hi,0)/100)
            else:
                terms.append(abs(m[key]-target)/100)
        elif key=='black_max':
            terms.append(max(0.,m['black']-target))
        elif key=='channel_mean':
            terms.append(mean(abs(a-b) for a,b in zip(m[key],target)))
        else:
            terms.append(abs(m[key]-target))
    return mean(terms) if terms else None


def _node(op, **params):
    return dict(pipeline=[dict(step=op,**params)],strength=1.)


def _candidates(stage,m,targets):
    if stage=='balance':
        if 'neutral' in targets:
            gains=m['blended_gains']
        elif 'channel_mean' in targets and min(m['channel_mean'])>1e-8:
            gains=tuple(t/v for t,v in zip(targets['channel_mean'],m['channel_mean']))
        else:
            return []
        if gains is None:
            return []
        return [_node('rgb_rebalance',r_gain=1+(gains[0]-1)*a,
                      g_gain=1+(gains[1]-1)*a,b_gain=1+(gains[2]-1)*a,
                      gain_ramp=.05) for a in (.25,.5,.75,1,1.25,1.5)
                if min(1+(v-1)*a for v in gains)>0]
    if stage=='tone' and 'median' in targets:
        v,t=m['median'],targets['median']
        estimate=log(t)/log(v) if .01<v<.99 and .01<t<.99 else 1.
        candidates=(.55,.7,.85,.95,1.05,1.15,1.35,1.65,2.)+tuple(1+(estimate-1)*a for a in (.5,1,1.5))
        return [_node('exposure',gamma=g,shadow_lift=0.) for g in candidates if .25<=g<=4]
    if stage=='skin' and 'skin_hue' in targets and m['skin_hue'] is not None:
        delta=(targets['skin_hue']-m['skin_hue']+180)%360-180
        out=[]
        for a in (.25,.5,.75,1.):
            n=resolve_recipe('red_skin_fix',a)[0]
            n['pipeline'][0]['hue_shift']=delta
            out.append(n)
        return out
    if stage=='saturation' and 'colorfulness' in targets:
        t=targets['colorfulness']
        if isinstance(t,(list,tuple)):
            t=max(t[0],min(t[1],m['colorfulness']))
        ratio=t/m['colorfulness'] if m['colorfulness']>1e-9 else 1.
        candidates=(.5,.7,.85,.95,1.05,1.15,1.35,1.6,2.,ratio)
        return [_node('global_sat',boost=g) for g in candidates if 0<=g<=3]
    if stage=='black' and ('black' in targets or 'black_max' in targets or 'shadow' in targets):
        return ([_node('black_crush',black_threshold=.1,transition_end=.25,crush_gamma=g)
                 for g in (1.25,1.5,2.,2.5,3.)]+
                [_node('exposure',gamma=1.,shadow_lift=v) for v in (.01,.025,.05,.1)])
    if stage=='highlight' and 'highlight' in targets:
        return [_node('highlight_protect',knee_start=.65,knee_ceiling=g)
                for g in (.75,.8,.85,.9,.95)]
    return []


def fit_frames(frames, *, space, targets, max_new_endpoints, tolerances,
               max_pixels=4096, max_frame_regression=0.):
    """Score identity and each candidate on every supplied representative frame.

    Explicit opt-in targets; no mandatory skin, saturation, exposure or lighting target.
    Caller supplies source identity, sampling coverage and common color profile.
    """
    if space!=SPACE:
        return dict(status='UNKNOWN',reason='established common display space required')
    allowed={'neutral','skin_hue','colorfulness','channel_mean','median','black','black_max','shadow','highlight'}
    if not targets or set(targets)-allowed or not 0<=max_new_endpoints<=1 or max_pixels<1 or max_frame_regression<0:
        raise ValueError('invalid fit policy')
    frames=[_patch(f) for f in frames]
    if not frames:
        return dict(status='UNKNOWN',reason='no observed frames')
    frames=[tuple(f[min(len(f)-1,i*len(f)//min(len(f),max_pixels))]
                  for i in range(min(len(f),max_pixels))) for f in frames]
    spread=aggregate(frames,tolerances=tolerances)
    if spread['status']!='CONSISTENT':
        return spread
    before=[measure(f) for f in frames]
    initial=[_score(m,targets) for m in before]
    if any(x is None for x in initial):
        return dict(status='UNKNOWN',reason='unobservable target')
    chain=[]
    current=frames
    score=median(initial)
    for stage in ('balance','tone','skin','saturation','black','highlight'):
        metrics=[measure(f) for f in current]
        scores=[_score(m,targets) for m in metrics]
        if any(s is None for s in scores):
            break
        mid=median(scores)
        rep=metrics[min(range(len(scores)),key=lambda i:abs(scores[i]-mid))]
        best=None
        for node in _candidates(stage,rep,targets):
            transformed=[preview_pixels(f,[node]) for f in current]
            measured=[measure(f) for f in transformed]
            errors=[_score(m,targets) for m in measured]
            if any(x is None for x in errors):
                continue
            if any(m['endpoint_fraction']-b['endpoint_fraction']>max_new_endpoints+1e-12
                   for m,b in zip(measured,before)):
                continue
            if any(e>i+max_frame_regression+1e-12 for e,i in zip(errors,initial)):
                continue
            v=median(errors)
            if v<score-1e-9:
                best=node,transformed,v
                score=v
        if best:
            node,current,score=best
            chain.append(node)
    return dict(status='IMPROVED' if chain else 'IDENTITY',chain=chain,before=initial,
                after=[_score(measure(f),targets) for f in current],spread=spread,
                sampled_pixels=[len(f) for f in frames])


def match_frames(reference, frames, *, reference_space, source_space,
                 max_new_endpoints, tolerances, **policy):
    if reference_space!=SPACE or source_space!=SPACE:
        return dict(status='UNKNOWN',reason='reference and source must share established display space')
    m=measure(reference)
    targets={k:m[k] for k in ('channel_mean','median','shadow','highlight','colorfulness')}
    return fit_frames(frames,space=source_space,targets=targets,
                      max_new_endpoints=max_new_endpoints,tolerances=tolerances,**policy)


def house_targets(*, neutral=False, skin=False):
    """Explicit opt-in to the source interior policy; exclude subject qualifiers by default."""
    targets=dict(load_recipes()['house_policy']['targets'])
    if not neutral:
        targets.pop('neutral')
    if not skin:
        targets.pop('skin_hue')
    return targets
