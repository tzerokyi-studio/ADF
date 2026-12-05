"""Candidate exact bidirectional map for independently accepted word anchors."""
from bisect import bisect_right
from fractions import Fraction
from dataclasses import dataclass

def exact(t):
    if isinstance(t,bool) or not isinstance(t,(str,int,Fraction)): raise ValueError('exact time required')
    return Fraction(t)

@dataclass(frozen=True)
class VoiceMap:
    old: tuple
    new: tuple
    @classmethod
    def from_accepted(cls,old_tokens,new_tokens,old_times,new_times,old_end,new_end):
        if not old_tokens or tuple(old_tokens)!=tuple(new_tokens) or any(not isinstance(x,str) or not x for x in old_tokens):
            raise ValueError('script identity mismatch')
        if len(old_tokens)!=len(old_times) or len(new_tokens)!=len(new_times): raise ValueError('anchor count')
        axes=[]
        for ts,end in ((old_times,old_end),(new_times,new_end)):
            xs=tuple(map(exact,ts));end=exact(end)
            if xs[0]<0 or xs[-1]>=end or any(b<=a for a,b in zip(xs,xs[1:])): raise ValueError('anchors not strictly increasing')
            axes.append(xs+(end,))
        if (axes[0][0]==0)!=(axes[1][0]==0): raise ValueError('leading silence requires explicit policy')
        if axes[0][0]>0: axes=[(Fraction(0),)+x for x in axes]
        return cls(*axes)
    def map(self,t,reverse=False):
        t=exact(t);a,b=(self.new,self.old) if reverse else (self.old,self.new)
        if not a[0]<=t<=a[-1]: raise ValueError('outside accepted mapping')
        if t==a[-1]: return b[-1]
        i=bisect_right(a,t)-1
        return b[i]+(t-a[i])*(b[i+1]-b[i])/(a[i+1]-a[i])
