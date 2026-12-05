"""Offline synthetic placement contract. Not a browser guard or signing service."""
import math
import unittest
from urllib.parse import urlsplit


def origin(url):
    try:
        p = urlsplit(url)
        if p.scheme != 'https' or not p.hostname or p.username is not None or p.password is not None:
            return None
        return (p.scheme, p.hostname.lower(), 443 if p.port is None else p.port)
    except (ValueError, TypeError):
        return None


def target_matches(actual, expected):
    keys = ('application', 'envelope', 'document', 'generation')
    a, e = actual['frames'], expected['frames']
    return (actual['logged_in'] is True and all(actual[k] == expected[k] for k in keys)
            and bool(a) and len(a) == len(e)
            and all(i[0] == j[0] and origin(i[1]) is not None and origin(i[1]) == origin(j[1]) for i, j in zip(a, e)))


def calibrate(points, tolerance, geometry, axis_aligned):
    if (axis_aligned is not True or not geometry or tolerance is None or not math.isfinite(tolerance)
            or tolerance < 0 or len(points) != 3 or any(len(p) != 4 or not all(map(math.isfinite, p)) for p in points)):
        raise ValueError('unsupported calibration')
    a, b, c = points
    axes = []
    for i in range(2):
        if len({a[i], b[i], c[i]}) != 3:
            raise ValueError('insufficient independent references')
        scale = (b[i+2]-a[i+2])/(b[i]-a[i])
        offset = a[i+2]-scale*a[i]
        if not math.isfinite(scale) or not math.isfinite(offset) or scale <= 0 or abs(offset+scale*c[i]-c[i+2]) > tolerance:
            raise ValueError('invalid transform')
        axes.append((offset, scale))
    return geometry, axes


def place(calibration, geometry, screen, size, bounds, role):
    if calibration[0] != geometry or role != 'signer':
        raise ValueError('stale geometry or wrong role')
    if any(len(pair) != 2 or not all(map(math.isfinite, pair)) for pair in (screen, size, bounds)):
        raise ValueError('invalid rectangle')
    xy = tuple((v-o)/s for v, (o,s) in zip(screen, calibration[1]))
    if any(not math.isfinite(x) or x < 0 or w <= 0 or b <= 0 or x+w > b for x,w,b in zip(xy,size,bounds)):
        raise ValueError('outside page')
    return xy


def field_review(expected, observed, tolerance, complete):
    if not expected or not math.isfinite(tolerance) or tolerance < 0 or len({r[0] for r in expected}) != len(expected):
        return 'UNKNOWN'
    by_id = {r[0]:r for r in expected}
    seen = set()
    for row in observed:
        if len(row) != 6 or not all(map(math.isfinite,row[4:])):
            return 'UNKNOWN'
        key = row[0]
        if key in seen or key not in by_id:
            return 'FAIL'
        seen.add(key)
        e = by_id[key]
        if row[:4] != e[:4] or any(abs(a-b) > tolerance for a,b in zip(row[4:],e[4:])):
            return 'FAIL'
    return ('PASS' if len(seen)==len(expected) else 'FAIL') if complete is True else 'UNKNOWN'


def decision(action, approval, target, now):
    if action == 'stop':
        return 'STOP_WITHOUT_SAVE'
    if action != 'send':
        return 'DRAFT_ONLY' if action == 'draft' else 'UNKNOWN_ACTION'
    if (approval and approval.get('authenticated') is True and approval.get('channel') == 'trusted-operator'
            and approval.get('action') == 'send' and approval.get('target') == target
            and math.isfinite(now) and math.isfinite(approval['expires']) and now < approval['expires']):
        return 'SEND_ELIGIBLE_NOT_EXECUTED'
    return 'DRAFT_ONLY'


class Probe(unittest.TestCase):
    def test_origin(self):
        self.assertEqual(origin('https://COMPOSER.test:443/a'),origin('https://composer.test'))
        for url in ('https://composer.test.evil.test','https://composer.test:444','https://composer.test:0','http://composer.test','https://user@composer.test','data:text/html,x'):
            with self.subTest(url=url): self.assertNotEqual(origin(url),origin('https://composer.test'))

    def test_target(self):
        expected=dict(application='composer',envelope='env1',document='doc1',generation='g1',frames=[('top','https://composer.test'),('frame','https://frame.test')])
        current={**expected,'logged_in':True}
        self.assertTrue(target_matches(current,expected))
        for k,v in [('logged_in',False),('document','doc2'),('envelope','env2'),('application','other'),('generation','g2'),('frames',[expected['frames'][0]]),('frames',[expected['frames'][0],('frame','https://other.test')])]:
            with self.subTest(key=k,value=v): self.assertFalse(target_matches({**current,k:v},expected))

    def test_axes(self):
        p=[(10,20,70,130),(110,220,270,430),(70,130,190,295)]
        self.assertEqual(calibrate(p,0,'g1',True),('g1',[(50,2),(100,1.5)]))
        for points,tol,aligned in [(p,None,True),(p,0,False),([p[0],(10,220,270,430),p[2]],0,True),([*p[:2],(70,130,191,295)],0,True),([*p[:2],p[0]],0,True),([(10,20,270,130),(110,220,70,430),(70,130,150,295)],0,True),([(10,20,math.inf,130),*p[1:]],0,True)]:
            with self.subTest(points=points,tolerance=tol,aligned=aligned):
                with self.assertRaises(ValueError): calibrate(points,tol,'g1',aligned)

    def test_place(self):
        c=('g1',[(50,2),(100,1.5)])
        self.assertEqual(place(c,'g1',(130,190),(20,10),(300,400),'signer'),(40,60))
        for g,s,role in [('g2',(130,190),'signer'),('g1',(130,190),'copy'),('g1',(640,190),'signer')]:
            with self.subTest(geometry=g,screen=s,role=role):
                with self.assertRaises(ValueError): place(c,g,s,(20,10),(300,400),role)

    def test_readback(self):
        a=('f1','p1','ours','signature',40,60)
        b=('f2','p1','theirs','date',120,250)
        expected=[a,b]
        for obs,complete,verdict in [(expected,True,'PASS'),([a],False,'UNKNOWN'),([a],True,'FAIL'),([a,a],True,'FAIL'),([('f1','p1','theirs','signature',40,60),b],True,'FAIL'),([('f1','p2','ours','signature',40,60),b],True,'FAIL'),([('f1','p1','ours','signature',41,60),b],True,'FAIL')]:
            with self.subTest(observed=obs,complete=complete): self.assertEqual(field_review(expected,obs,0,complete),verdict)

    def test_approval(self):
        target=('env1','doc-digest','evidence-digest',(('ours','signer',1),('theirs','signer',2),('cc','copy',3)))
        a=dict(authenticated=True,channel='trusted-operator',action='send',target=target,expires=10)
        self.assertEqual(decision('send',a,target,9),'SEND_ELIGIBLE_NOT_EXECUTED')
        self.assertEqual(decision('draft',a,target,9),'DRAFT_ONLY')
        self.assertEqual(decision('stop',a,target,9),'STOP_WITHOUT_SAVE')
        for approval,t,now in [(a,target,10),(None,target,9),({**a,'channel':'page'},target,9),({**a,'authenticated':False},target,9),({**a,'action':'draft'},target,9),(a,('env2',*target[1:]),9),(a,(target[0],'other',*target[2:]),9),(a,(*target[:2],'other',target[3]),9),(a,(*target[:3],tuple(reversed(target[3]))),9)]:
            with self.subTest(approval=approval,target=t,now=now): self.assertEqual(decision('send',approval,t,now),'DRAFT_ONLY')


if __name__=='__main__': unittest.main()
